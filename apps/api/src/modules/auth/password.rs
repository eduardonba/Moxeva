//! Senhas: política, hash com Argon2id e verificação.
//!
//! Cada hash usa 19 MiB de memória e dezenas de milissegundos de CPU. Por isso roda fora das
//! threads que atendem requisições e com um número máximo de hashes simultâneos.

use std::{collections::HashSet, sync::Arc, sync::LazyLock, time::Duration};

use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::shared::{error::AppError, secret::Secret};

const MIN_CHARS: usize = 12;
const MAX_CHARS: usize = 128;
const BRAND: &str = "moxeva";
/// Abaixo disso a parte local do e-mail aparece por acaso em qualquer frase.
const MIN_EMAIL_LOCAL_CHARS: usize = 4;

// Parâmetros da OWASP para Argon2id. Mudar aqui refaz os hashes no próximo login de cada pessoa.
const MEMORY_KIB: u32 = 19 * 1024;
const ITERATIONS: u32 = 2;
const LANES: u32 = 1;

/// Senhas mais comuns com 12 ou mais caracteres (ver scripts/update-common-passwords.ps1).
static COMMON: LazyLock<HashSet<&'static str>> =
    LazyLock::new(|| include_str!("common_passwords.txt").lines().collect());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasswordIssue {
    TooShort,
    TooLong,
    Common,
    ContainsBrand,
    ContainsEmail,
}

impl PasswordIssue {
    pub fn code(self) -> &'static str {
        match self {
            Self::TooShort => "too_short",
            Self::TooLong => "too_long",
            Self::Common => "common_password",
            Self::ContainsBrand => "contains_brand",
            Self::ContainsEmail => "contains_email",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::TooShort => "Use pelo menos 12 caracteres.",
            Self::TooLong => "Use no máximo 128 caracteres.",
            Self::Common => "Esta senha é muito comum. Escolha outra.",
            Self::ContainsBrand => "Não use o nome Moxeva na senha.",
            Self::ContainsEmail => "Não use seu e-mail na senha.",
        }
    }
}

/// Regras da senha: tamanho em caracteres, sem exigir maiúsculas, números ou símbolos.
pub fn check_policy(password: &str, email: &str) -> Result<(), PasswordIssue> {
    let length = password.chars().count();
    if length < MIN_CHARS {
        return Err(PasswordIssue::TooShort);
    }
    if length > MAX_CHARS {
        return Err(PasswordIssue::TooLong);
    }
    let lowered = password.to_lowercase();
    if COMMON.contains(lowered.as_str()) {
        return Err(PasswordIssue::Common);
    }
    if lowered.contains(BRAND) {
        return Err(PasswordIssue::ContainsBrand);
    }
    let local = email
        .split('@')
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    if local.chars().count() >= MIN_EMAIL_LOCAL_CHARS && lowered.contains(&local) {
        return Err(PasswordIssue::ContainsEmail);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// `needs_rehash`: o hash guardado usa parâmetros antigos.
    Match {
        needs_rehash: bool,
    },
    Mismatch,
}

/// Calcula e confere hashes com um teto de execuções simultâneas.
#[derive(Clone)]
pub struct Passwords {
    argon2: Argon2<'static>,
    slots: Arc<Semaphore>,
    wait: Duration,
    /// Conferido quando a conta não existe, para a resposta levar o mesmo tempo.
    decoy: Arc<str>,
}

impl Passwords {
    pub fn new(max_parallel: usize, wait: Duration) -> Result<Self, AppError> {
        let params = Params::new(MEMORY_KIB, ITERATIONS, LANES, None)
            .map_err(|_| AppError::Internal("parâmetros do Argon2id inválidos"))?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let decoy = hash_with(&argon2, "conta inexistente")?;
        Ok(Self {
            argon2,
            slots: Arc::new(Semaphore::new(max_parallel)),
            wait,
            decoy: decoy.into(),
        })
    }

    pub async fn hash(&self, password: Secret) -> Result<String, AppError> {
        let argon2 = self.argon2.clone();
        self.run(move || hash_with(&argon2, password.expose()))
            .await
    }

    /// `stored` vazio significa conta inexistente: o custo é o mesmo e o resultado, sempre negativo.
    pub async fn verify(
        &self,
        password: Secret,
        stored: Option<String>,
    ) -> Result<Verdict, AppError> {
        let argon2 = self.argon2.clone();
        let exists = stored.is_some();
        let phc = stored.unwrap_or_else(|| self.decoy.to_string());
        let verdict = self
            .run(move || verify_with(&argon2, password.expose(), &phc))
            .await?;
        Ok(if exists { verdict } else { Verdict::Mismatch })
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T, AppError> + Send + 'static,
    ) -> Result<T, AppError> {
        let slot = self.slot().await?;
        tokio::task::spawn_blocking(move || {
            // A vaga acompanha o cálculo: se a requisição for cancelada, ele termina mesmo assim.
            let _slot = slot;
            work()
        })
        .await
        .map_err(|_| AppError::Internal("falha ao calcular o hash da senha"))?
    }

    async fn slot(&self) -> Result<OwnedSemaphorePermit, AppError> {
        let acquire = Arc::clone(&self.slots).acquire_owned();
        match tokio::time::timeout(self.wait, acquire).await {
            Ok(Ok(permit)) => Ok(permit),
            _ => Err(AppError::Busy),
        }
    }
}

fn hash_with(argon2: &Argon2<'_>, password: &str) -> Result<String, AppError> {
    argon2
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|_| AppError::Internal("falha ao calcular o hash da senha"))
}

fn verify_with(argon2: &Argon2<'_>, password: &str, phc: &str) -> Result<Verdict, AppError> {
    let stored = PasswordHash::new(phc)
        .map_err(|_| AppError::Internal("hash de senha guardado em formato inválido"))?;
    if argon2
        .verify_password(password.as_bytes(), &stored)
        .is_err()
    {
        return Ok(Verdict::Mismatch);
    }
    let current = Params::try_from(&stored).is_ok_and(|params| {
        (params.m_cost(), params.t_cost(), params.p_cost()) == (MEMORY_KIB, ITERATIONS, LANES)
    });
    Ok(Verdict::Match {
        needs_rehash: !current,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Duration;

    use argon2::{Algorithm, Argon2, Params, Version};

    use super::{COMMON, PasswordIssue, Passwords, Verdict, check_policy, hash_with};
    use crate::shared::{error::AppError, secret::Secret};

    fn passwords() -> Passwords {
        Passwords::new(4, Duration::from_secs(30)).unwrap()
    }

    #[test]
    fn politica_conta_caracteres_e_nao_bytes() {
        assert_eq!(check_policy(&"ção".repeat(4), "a@x.com"), Ok(()));
        assert_eq!(
            check_policy(&"🔑".repeat(11), "a@x.com"),
            Err(PasswordIssue::TooShort)
        );
        assert_eq!(check_policy(&"é".repeat(128), "a@x.com"), Ok(()));
        assert_eq!(
            check_policy(&"é".repeat(129), "a@x.com"),
            Err(PasswordIssue::TooLong)
        );
    }

    #[test]
    fn politica_recusa_senha_comum_marca_e_email() {
        let common = COMMON.iter().next().unwrap().to_uppercase();
        let cases = [
            (common.as_str(), "z@x.com", Err(PasswordIssue::Common)),
            (
                "minha-Moxeva-1",
                "z@x.com",
                Err(PasswordIssue::ContainsBrand),
            ),
            (
                "Joana.Silva!2026",
                "joana.silva@x.com",
                Err(PasswordIssue::ContainsEmail),
            ),
            // "ana" tem menos de 4 caracteres: não conta como e-mail na senha.
            ("ana-gosta-de-uva", "ana@x.com", Ok(())),
        ];
        for (password, email, expected) in cases {
            assert_eq!(check_policy(password, email), expected, "{password}");
        }
    }

    #[test]
    fn lista_tem_pelo_menos_3000_senhas_longas() {
        assert!(COMMON.len() >= 3000, "{}", COMMON.len());
        assert!(
            COMMON
                .iter()
                .all(|entry| entry.chars().count() >= 12 && entry.to_lowercase() == **entry)
        );
    }

    #[tokio::test]
    async fn hash_usa_argon2id_com_os_parametros_da_spec() {
        let hash = passwords()
            .hash(Secret::new("uma frase qualquer"))
            .await
            .unwrap();
        assert!(
            hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
            "{hash}"
        );
    }

    #[tokio::test]
    async fn senha_com_espacos_e_emoji_e_preservada() {
        let passwords = passwords();
        let hash = passwords
            .hash(Secret::new("  senha 🔑 çá  "))
            .await
            .unwrap();
        let same = passwords
            .verify(Secret::new("  senha 🔑 çá  "), Some(hash.clone()))
            .await
            .unwrap();
        let trimmed = passwords
            .verify(Secret::new("senha 🔑 çá"), Some(hash))
            .await
            .unwrap();
        assert_eq!(
            (same, trimmed),
            (
                Verdict::Match {
                    needs_rehash: false
                },
                Verdict::Mismatch
            )
        );
    }

    #[tokio::test]
    async fn hash_antigo_pede_atualizacao() {
        let old = Argon2::new(
            Algorithm::Argon2id,
            Version::V0x13,
            Params::new(19 * 1024, 1, 1, None).unwrap(),
        );
        let hash = hash_with(&old, "uma frase qualquer").unwrap();
        let verdict = passwords()
            .verify(Secret::new("uma frase qualquer"), Some(hash))
            .await
            .unwrap();
        assert_eq!(verdict, Verdict::Match { needs_rehash: true });
    }

    #[tokio::test]
    async fn usuario_inexistente_nunca_confere() {
        let verdict = passwords()
            .verify(Secret::new("conta inexistente"), None)
            .await
            .unwrap();
        assert_eq!(verdict, Verdict::Mismatch);
    }

    /// Prova que a conta inexistente também passa pelo cálculo do hash.
    #[tokio::test]
    async fn sem_vaga_responde_ocupado_com_ou_sem_usuario() {
        let passwords = Passwords::new(0, Duration::from_millis(10)).unwrap();
        for stored in [None, Some("$argon2id$qualquer".to_owned())] {
            let result = passwords.verify(Secret::new("x"), stored).await;
            assert!(matches!(result, Err(AppError::Busy)));
        }
    }
}
