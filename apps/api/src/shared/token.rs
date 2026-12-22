//! Tokens aleatórios de sessão e de links enviados por e-mail.
//!
//! O valor vai para a pessoa (cookie ou link); o banco guarda só o SHA-256. Um hash rápido basta
//! aqui porque o token tem 256 bits aleatórios: não há o que adivinhar, ao contrário de uma senha.

use std::fmt;

use sha2::{Digest, Sha256};

use super::error::AppError;

const BYTES: usize = 32;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Token(String);

impl Token {
    pub fn generate() -> Result<Self, AppError> {
        let mut bytes = [0_u8; BYTES];
        getrandom::fill(&mut bytes)
            .map_err(|_| AppError::Internal("gerador de números aleatórios indisponível"))?;
        Ok(Self(to_hex(&bytes)))
    }

    /// Aceita só o formato que [`Token::generate`] produz.
    pub fn parse(raw: &str) -> Option<Self> {
        let valid = raw.len() == BYTES * 2
            && raw
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        valid.then(|| Self(raw.to_owned()))
    }

    pub fn hash(&self) -> [u8; 32] {
        Sha256::digest(self.0.as_bytes()).into()
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token([REDACTED])")
    }
}

fn to_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .map(|nibble| char::from(DIGITS[usize::from(nibble)]))
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::HashSet;

    use super::{Token, to_hex};

    #[test]
    fn token_nao_aparece_no_debug() {
        let token = Token::generate().unwrap();
        assert!(!format!("{token:?}").contains(token.expose()));
    }

    #[test]
    fn tokens_sao_unicos_e_voltam_pelo_parse() {
        let tokens: HashSet<Token> = (0..1000).map(|_| Token::generate().unwrap()).collect();
        assert_eq!(tokens.len(), 1000);
        assert!(
            tokens
                .iter()
                .all(|token| Token::parse(token.expose()).as_ref() == Some(token))
        );
    }

    #[test]
    fn hash_e_sha256_do_texto() {
        let token = Token::parse(&"0".repeat(64)).unwrap();
        assert_eq!(
            to_hex(&token.hash()),
            "60e05bd1b195af2f94112fa7197a5c88289058840ce7c6df9693756bc6250f55"
        );
    }

    #[test]
    fn parse_recusa_formato_invalido() {
        let short = "a".repeat(63);
        let upper = "A".repeat(64);
        let path = format!("../{}", "a".repeat(61));
        for raw in ["", &short, &upper, &path] {
            assert!(Token::parse(raw).is_none(), "{raw}");
        }
    }
}
