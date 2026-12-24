//! Endereço da empresa: a parte de `/t/{slug}` que diz qual é.

use std::ops::RangeInclusive;

const LENGTH: RangeInclusive<usize> = 3..=50;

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

#[cfg(test)]
mod tests {
    use super::is_valid;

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
}
