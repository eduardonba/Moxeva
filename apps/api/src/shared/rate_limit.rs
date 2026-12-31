//! Limites de tentativas, em memória e com janela fixa.
//!
//! Valem por instância da API: com mais de uma, cada uma conta separado (ver a especificação da
//! Etapa 4, riscos aceitos).

use std::{
    collections::{HashMap, hash_map::Entry},
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use tokio::time::Instant;

/// Limite atingido, com o tempo que falta para a janela acabar.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("tentativas demais")]
pub struct RateLimited {
    pub retry_after: Duration,
}

#[derive(Debug)]
pub struct Limit {
    pub name: &'static str,
    pub max: u32,
    pub window: Duration,
}

impl Limit {
    const fn new(name: &'static str, max: u32, window_secs: u64) -> Self {
        Self {
            name,
            max,
            window: Duration::from_secs(window_secs),
        }
    }
}

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;

/// Senhas erradas da mesma conta, vindas do mesmo endereço.
pub static LOGIN_EMAIL_IP: Limit = Limit::new("login_email_ip", 10, 15 * MINUTE);
/// Senhas erradas de quem abre a administração do Moxeva. Soma-se aos limites do login.
pub static PLATFORM_PASSWORD: Limit = Limit::new("platform_password", 5, 15 * MINUTE);
pub static LOGIN_IP: Limit = Limit::new("login_ip", 60, 15 * MINUTE);
/// Teto da conta somando todos os endereços. É alto para que ninguém bloqueie outra pessoa.
pub static LOGIN_EMAIL: Limit = Limit::new("login_email", 100, HOUR);
/// Links de cadastro para o mesmo e-mail: quem não pediu não pode receber uma enxurrada.
pub static SIGNUP_EMAIL: Limit = Limit::new("signup_email", 3, HOUR);
/// Recuperação de senha: baixo por endereço e alto por conta, como no login. Com um só limite por
/// conta, qualquer um esgotaria os pedidos da dona e a deixaria sem recuperar a senha.
pub static RESET_EMAIL_IP: Limit = Limit::new("reset_email_ip", 3, HOUR);
pub static RESET_EMAIL: Limit = Limit::new("reset_email", 20, HOUR);
pub static MAIL_IP: Limit = Limit::new("mail_ip", 20, HOUR);
pub static TOKEN_IP: Limit = Limit::new("token_ip", 30, 15 * MINUTE);
/// Convites enviados por uma empresa, somando os reenvios.
pub static INVITATION_TENANT: Limit = Limit::new("invitation_tenant", 20, HOUR);
/// Da mesma empresa para o mesmo e-mail: reenviar não pode encher a caixa de alguém.
pub static INVITATION_EMAIL: Limit = Limit::new("invitation_email", 3, HOUR);
/// Os dois somam todas as empresas: sem eles, cada empresa nova começaria a contar do zero.
pub static INVITATION_SENDER: Limit = Limit::new("invitation_sender", 40, HOUR);
/// Maior que os 15 de uma conta com 5 empresas: sozinha, ela não impede os convites dos outros.
pub static INVITATION_RECIPIENT: Limit = Limit::new("invitation_recipient", 20, HOUR);
/// Respostas pelo mesmo link de proposta. Só conta depois de o link existir.
pub static PROPOSAL_ANSWER: Limit = Limit::new("proposal_answer", 10, 15 * MINUTE);
/// Trocas da logo de uma empresa, também as recusadas: conferir uma imagem custa o mesmo.
pub static TENANT_LOGO: Limit = Limit::new("tenant_logo", 10, HOUR);
/// PDFs pedidos por alguém da empresa, somando orçamentos e propostas.
pub static PDF_USER: Limit = Limit::new("pdf_user", 20, MINUTE);
/// PDFs pedidos por quem tem o link de uma proposta. Só conta depois de o link existir.
pub static PDF_IP: Limit = Limit::new("pdf_ip", 10, MINUTE);
pub static USER: Limit = Limit::new("user", 300, MINUTE);
pub static PUBLIC_IP: Limit = Limit::new("public_ip", 120, MINUTE);
/// Recusas gravadas na auditoria por pessoa, empresa e permissão. As demais só recebem o 403.
pub static ACCESS_DENIED: Limit = Limit::new("access_denied", 1, MINUTE);

/// Um contador: o limite, de quem é (e-mail, endereço ou pessoa) e, se houver, um recorte.
pub type Hit<'a> = (&'static Limit, &'a str, &'a str);

/// Contadores de um limite, por dono e recorte.
type Counters = HashMap<(Box<str>, Box<str>), Counter>;

#[derive(Debug)]
struct Counter {
    started: Instant,
    window: Duration,
    count: u32,
}

impl Counter {
    fn new(started: Instant, window: Duration) -> Self {
        Self {
            started,
            window,
            count: 0,
        }
    }

    fn expired(&self, now: Instant) -> bool {
        now.duration_since(self.started) >= self.window
    }
}

/// Cada limite tem espaço próprio: encher um deles não afeta os outros.
#[derive(Debug)]
pub struct RateLimiter {
    limits: Mutex<HashMap<&'static str, Counters>>,
    max_per_limit: usize,
}

impl RateLimiter {
    pub fn new(max_per_limit: usize) -> Self {
        Self {
            limits: Mutex::new(HashMap::new()),
            max_per_limit,
        }
    }

    /// Conta uma tentativa e recusa a que passar do limite.
    pub fn hit(
        &self,
        limit: &'static Limit,
        subject: &str,
        scope: &str,
    ) -> Result<(), RateLimited> {
        self.hit_all(&[(limit, subject, scope)])
    }

    /// Conta em todos os limites ou em nenhum: se um recusar, os outros não são gastos.
    pub fn hit_all(&self, hits: &[Hit<'_>]) -> Result<(), RateLimited> {
        let now = Instant::now();
        let mut limits = self.lock();
        for (limit, subject, scope) in hits {
            if let Some(counter) = limits
                .get(limit.name)
                .and_then(|counters| counters.get(&key(subject, scope)))
                && !counter.expired(now)
                && counter.count >= limit.max
            {
                return Err(RateLimited {
                    retry_after: counter.window - now.duration_since(counter.started),
                });
            }
        }
        for (limit, subject, scope) in hits {
            let counters = limits.entry(limit.name).or_default();
            let key = key(subject, scope);
            if counters.len() >= self.max_per_limit && !counters.contains_key(&key) {
                tracing::warn!(limit = limit.name, "limite de tentativas sem espaço");
                make_room(counters, now);
            }
            let counter = counters
                .entry(key)
                .or_insert_with(|| Counter::new(now, limit.window));
            if counter.expired(now) {
                *counter = Counter::new(now, limit.window);
            }
            counter.count += 1;
        }
        Ok(())
    }

    /// Devolve tentativas contadas antes de saber o resultado (ex.: login que deu certo).
    pub fn refund(&self, hits: &[Hit<'_>]) {
        let mut limits = self.lock();
        for (limit, subject, scope) in hits {
            let counters = limits.entry(limit.name).or_default();
            if let Entry::Occupied(mut entry) = counters.entry(key(subject, scope)) {
                let counter = entry.get_mut();
                counter.count = counter.count.saturating_sub(1);
                if counter.count == 0 {
                    entry.remove();
                }
            }
        }
    }

    /// Zera um limite de alguém em todos os recortes (ex.: a conta em todos os endereços).
    pub fn clear_subject(&self, limit: &'static Limit, subject: &str) {
        if let Some(counters) = self.lock().get_mut(limit.name) {
            counters.retain(|(owner, _), _| &**owner != subject);
        }
    }

    /// Libera a memória das janelas que já acabaram.
    pub fn sweep(&self) {
        let now = Instant::now();
        for counters in self.lock().values_mut() {
            counters.retain(|_, counter| !counter.expired(now));
            counters.shrink_to_fit();
        }
    }

    /// Um pânico com a trava presa não corrompe os contadores: seguir é melhor que parar a API.
    fn lock(&self) -> MutexGuard<'_, HashMap<&'static str, Counters>> {
        self.limits.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn key(subject: &str, scope: &str) -> (Box<str>, Box<str>) {
    (subject.into(), scope.into())
}

/// Tira uma janela vencida ou, se não houver, a que tem menos tentativas (a mais antiga, no
/// empate). Assim uma enxurrada de endereços novos não apaga quem já errou várias vezes.
fn make_room(counters: &mut Counters, now: Instant) {
    let weakest = counters
        .iter()
        .min_by_key(|(_, counter)| (!counter.expired(now), counter.count, counter.started))
        .map(|(key, _)| key.clone());
    if let Some(key) = weakest {
        counters.remove(&key);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::{collections::HashMap, time::Duration};

    use tokio::time::advance;

    use super::{LOGIN_EMAIL, LOGIN_EMAIL_IP, LOGIN_IP, Limit, MAIL_IP, RateLimiter};

    const ANA: &str = "ana@x.com";

    fn entries(limiter: &RateLimiter, limit: &'static Limit) -> usize {
        limiter.lock().get(limit.name).map_or(0, HashMap::len)
    }

    fn exhaust(limiter: &RateLimiter, ip: &str) {
        for _ in 0..LOGIN_EMAIL_IP.max {
            limiter.hit(&LOGIN_EMAIL_IP, ANA, ip).unwrap();
        }
    }

    #[tokio::test(start_paused = true)]
    async fn recusa_depois_do_maximo_e_libera_no_fim_da_janela() {
        let limiter = RateLimiter::new(100);
        exhaust(&limiter, "1.1.1.1");
        advance(Duration::from_secs(60)).await;
        let wait = limiter
            .hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1")
            .unwrap_err()
            .retry_after;
        assert_eq!(wait, Duration::from_secs(14 * 60));
        advance(wait).await;
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn contadores_sao_independentes() {
        let limiter = RateLimiter::new(100);
        exhaust(&limiter, "1.1.1.1");
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "2.2.2.2").is_ok());
        assert!(limiter.hit(&LOGIN_EMAIL_IP, "bia@x.com", "1.1.1.1").is_ok());
        assert!(limiter.hit(&LOGIN_IP, ANA, "1.1.1.1").is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn hit_all_nao_gasta_nada_quando_um_limite_recusa() {
        let limiter = RateLimiter::new(100);
        exhaust(&limiter, "1.1.1.1");
        for _ in 0..200 {
            let hits = [(&LOGIN_EMAIL, ANA, ""), (&LOGIN_EMAIL_IP, ANA, "1.1.1.1")];
            assert!(limiter.hit_all(&hits).is_err());
        }
        assert!(limiter.hit(&LOGIN_EMAIL, ANA, "").is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn devolver_libera_uma_tentativa() {
        let limiter = RateLimiter::new(100);
        exhaust(&limiter, "1.1.1.1");
        limiter.refund(&[(&LOGIN_EMAIL_IP, ANA, "1.1.1.1")]);
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_ok());
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn limpar_a_conta_zera_todos_os_ips_dela() {
        let limiter = RateLimiter::new(100);
        for ip in ["1.1.1.1", "2.2.2.2"] {
            exhaust(&limiter, ip);
        }
        limiter.clear_subject(&LOGIN_EMAIL_IP, ANA);
        for ip in ["1.1.1.1", "2.2.2.2"] {
            assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, ip).is_ok());
        }
    }

    #[tokio::test(start_paused = true)]
    async fn encher_um_limite_nao_desliga_os_outros() {
        let limiter = RateLimiter::new(2);
        for ip in ["1.1.1.1", "2.2.2.2", "3.3.3.3"] {
            limiter.hit(&MAIL_IP, ip, "").unwrap();
        }
        exhaust(&limiter, "1.1.1.1");
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn sem_espaco_a_tentativa_nova_ainda_conta() {
        let limiter = RateLimiter::new(2);
        for ip in ["2.2.2.2", "3.3.3.3"] {
            limiter.hit(&LOGIN_EMAIL_IP, ANA, ip).unwrap();
        }
        exhaust(&limiter, "1.1.1.1");
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_err());
    }

    /// Encher a tabela com endereços novos não apaga quem já errou várias vezes.
    #[tokio::test(start_paused = true)]
    async fn sem_espaco_sai_quem_tem_menos_tentativas() {
        let limiter = RateLimiter::new(2);
        exhaust(&limiter, "1.1.1.1");
        for ip in ["2.2.2.2", "3.3.3.3", "4.4.4.4"] {
            advance(Duration::from_secs(1)).await;
            limiter.hit(&LOGIN_EMAIL_IP, ANA, ip).unwrap();
        }
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn memoria_tem_teto() {
        let limiter = RateLimiter::new(2);
        for ip in ["1.1.1.1", "2.2.2.2", "3.3.3.3"] {
            assert!(limiter.hit(&LOGIN_IP, ip, "").is_ok());
        }
        assert_eq!(entries(&limiter, &LOGIN_IP), 2);

        advance(LOGIN_IP.window).await;
        limiter.sweep();
        assert_eq!(entries(&limiter, &LOGIN_IP), 0);
        assert!(limiter.hit(&LOGIN_IP, "3.3.3.3", "").is_ok());
        assert_eq!(entries(&limiter, &LOGIN_IP), 1);
    }
}
