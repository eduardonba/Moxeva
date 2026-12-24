//! Endereço da empresa: a parte de `/t/{slug}` que diz qual é.

use std::ops::RangeInclusive;

use unicode_normalization::UnicodeNormalization;

use crate::shared::error::AppError;

const LENGTH: RangeInclusive<usize> = 3..=50;
const SUFFIX_CHARS: usize = 4;
/// Sobra lugar para o hífen e o sufixo.
const MAX_BASE_CHARS: usize = *LENGTH.end() - 1 - SUFFIX_CHARS;
/// Quando nada do nome serve, como em `日本`.
const FALLBACK: &str = "empresa";
/// Podem virar páginas do app ou se passar por nós.
const RESERVED: [&str; 11] = [
    "admin",
    "ajuda",
    "api",
    "app",
    "conta",
    "empresa",
    "empresas",
    "moxeva",
    "seguranca",
    "sistema",
    "suporte",
];

/// O formato da restrição de `tenants.slug`. Conferir antes evita levar qualquer texto digitado
/// no endereço até o banco, que recusa alguns com erro (`%00`).
pub fn is_valid(slug: &str) -> bool {
    LENGTH.contains(&slug.len())
        && slug.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// Endereço tirado do nome: `Ateliê Lume` vira `atelie-lume`. Vazio se não sobrar nada.
pub fn base(name: &str) -> String {
    let mut slug = String::new();
    let letters = name
        .nfd()
        .filter(|letter| !unicode_normalization::char::is_combining_mark(*letter));
    for letter in letters {
        if letter.is_ascii_alphanumeric() {
            slug.push(letter.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.truncate(MAX_BASE_CHARS);
    slug.truncate(slug.trim_end_matches('-').len());
    slug
}

/// Dá para usar sem sufixo, se nenhuma outra empresa já usa.
pub fn is_available(base: &str) -> bool {
    is_valid(base) && !RESERVED.contains(&base)
}

/// Endereço com 4 letras ou números sorteados no fim.
pub fn with_suffix(base: &str) -> Result<String, AppError> {
    const ALPHABET: &[u8; 36] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut random = [0; SUFFIX_CHARS];
    getrandom::fill(&mut random)
        .map_err(|_| AppError::Internal("gerador de números aleatórios indisponível"))?;
    let base = if base.is_empty() { FALLBACK } else { base };
    // O resto da divisão favorece um pouco as primeiras letras. Não importa: o sufixo só evita
    // endereços repetidos, e não protege nada.
    let suffix = random
        .iter()
        .map(|byte| char::from(ALPHABET[usize::from(*byte) % ALPHABET.len()]));
    Ok(format!("{base}-{}", suffix.collect::<String>()))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{base, is_available, is_valid, with_suffix};

    #[test]
    fn formato_do_endereco() {
        let (limit, over) = ("a".repeat(50), "a".repeat(51));
        for slug in ["abc", "atelie-lume", "a-1", "123", &limit] {
            assert!(is_valid(slug), "{slug}");
        }
        for slug in [
            "", "ab", "ATELIE", "ateliê", "a b", "-abc", "abc-", "a--b", "a/b", "abc\0", &over,
        ] {
            assert!(!is_valid(slug), "{slug:?}");
        }
    }

    #[test]
    fn endereco_sai_do_nome() {
        for (name, slug) in [
            ("Ateliê Lume", "atelie-lume"),
            ("  João & Maria - Ltda. ", "joao-maria-ltda"),
            ("ÇÃO 100%", "cao-100"),
            ("Café–Bar", "cafe-bar"),
            ("日本", ""),
            ("!!!", ""),
        ] {
            assert_eq!(base(name), slug, "{name}");
        }
    }

    #[test]
    fn nome_longo_e_cortado_sem_hifen_no_fim() {
        assert_eq!(base(&"a".repeat(80)), "a".repeat(45));
        let cut_at_hyphen = format!("{} {}", "a".repeat(44), "b".repeat(35));
        assert_eq!(base(&cut_at_hyphen), "a".repeat(44));
    }

    #[test]
    fn endereco_curto_ou_reservado_nao_fica_sem_sufixo() {
        for slug in ["", "e", "ab", "admin", "moxeva", "api"] {
            assert!(!is_available(slug), "{slug}");
        }
        assert!(is_available("atelie-lume"));
    }

    #[test]
    fn com_sufixo_o_endereco_e_sempre_valido() {
        assert!(with_suffix("").unwrap().starts_with("empresa-"));
        let longest = base(&"a".repeat(80));
        for base in ["", "e", "admin", &longest] {
            let slug = with_suffix(base).unwrap();
            assert!(is_valid(&slug), "{slug}");
        }
        assert_ne!(with_suffix("a").unwrap(), with_suffix("a").unwrap());
    }
}
