//! Texto de busca: como cada cadastro é gravado e como o que a pessoa digita é comparado com ele.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// O índice do banco recusa linhas com mais de uns 2.700 bytes.
const MAX_BYTES: usize = 2000;

/// Minúsculas, sem acentos e com espaços simples.
pub fn normalize(text: &str) -> String {
    let plain: String = text
        .to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Texto gravado num cadastro. O nome vem primeiro, porque também é por este texto que as listas
/// são ordenadas.
pub fn text(name: &str, extra: &[Option<&str>]) -> String {
    let mut text = normalize(name);
    for part in extra.iter().flatten() {
        let part = normalize(part);
        if !part.is_empty() {
            text.push('\n');
            text.push_str(&part);
        }
    }
    text.truncate(text.floor_char_boundary(MAX_BYTES));
    text
}

/// O que procurar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Needle {
    pub text: String,
    /// O mesmo sem a pontuação de documento e telefone, quando parece ser um.
    pub compact: Option<String>,
}

impl Needle {
    /// Vazio quando não há o que procurar.
    pub fn parse(typed: &str) -> Option<Self> {
        let text = normalize(typed);
        if text.is_empty() {
            return None;
        }
        // Um símbolo que documento e telefone não têm, como em `50%`, é parte do que se procura.
        let looks_like_number = text.contains(|c: char| c.is_ascii_digit())
            && text.chars().all(|c| {
                c.is_alphanumeric() || matches!(c, '.' | '/' | '-' | '(' | ')' | '+' | ' ')
            });
        let compact =
            looks_like_number.then(|| text.chars().filter(|c| c.is_alphanumeric()).collect());
        Some(Self { text, compact })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Needle, normalize, text};

    #[test]
    fn busca_ignora_acento_e_pontuacao() {
        assert_eq!(normalize("  ÁGUA & Luz "), "agua & luz");
        assert_eq!(normalize("Ótica\r\n\tCentral\u{0}"), "otica central");
        for (typed, compact) in [
            ("12.345.678/0001-95", Some("12345678000195")),
            ("12.ABC.345", Some("12abc345")),
            ("(11) 98765", Some("1198765")),
            ("+55", Some("55")),
            // Com um símbolo que documento e telefone não têm, só o texto como foi digitado.
            ("50%", None),
            ("a_1", None),
            ("ana", None),
            (".", None),
        ] {
            let needle = Needle::parse(typed).unwrap();
            assert_eq!(needle.compact.as_deref(), compact, "{typed}");
            assert_eq!(needle.text, normalize(typed), "{typed}");
        }
        for empty in ["", "  ", "\0", "\u{301}"] {
            assert_eq!(Needle::parse(empty), None, "{empty:?}");
        }
    }

    #[test]
    fn texto_de_busca_junta_os_campos() {
        let found = text(
            "Ótica",
            &[Some("52998224725"), None, Some(""), Some("A@X.com")],
        );
        assert_eq!(found, "otica\n52998224725\na@x.com");
    }

    #[test]
    fn texto_de_busca_cabe_no_indice() {
        let email = "각".repeat(250);
        let found = text(&"각".repeat(120), &[Some(email.as_str())]);
        assert!((1990..=2000).contains(&found.len()), "{}", found.len());
    }
}
