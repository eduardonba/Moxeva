//! CPF e CNPJ.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cpf,
    Cnpj,
}

impl Kind {
    /// Reconhece um documento já normalizado, com os dígitos verificadores corretos. O CNPJ pode
    /// ter letras nas 12 primeiras posições.
    pub fn of(document: &str) -> Option<Self> {
        let (kind, base, highest) = match document.len() {
            11 => (Self::Cpf, 9, 11),
            14 => (Self::Cnpj, 12, 9),
            _ => return None,
        };
        let bytes = document.as_bytes();
        let (head, digits) = bytes.split_at(base);
        let fits = |byte: &u8| match kind {
            Self::Cpf => byte.is_ascii_digit(),
            Self::Cnpj => byte.is_ascii_digit() || byte.is_ascii_uppercase(),
        };
        // Com todos iguais os dígitos fecham, mas o número não existe.
        let repeated = bytes.windows(2).all(|pair| pair[0] == pair[1]);
        if repeated || !head.iter().all(fits) || !digits.iter().all(u8::is_ascii_digit) {
            return None;
        }
        (base..bytes.len())
            .all(|end| check_digit(&bytes[..end], highest) == value(bytes[end]))
            .then_some(kind)
    }
}

/// Quanto vale cada caractere: `0` vale 0 e `A` vale 17, como define a Receita Federal.
fn value(byte: u8) -> u32 {
    u32::from(byte - b'0')
}

/// Da direita para a esquerda, os pesos vão de 2 até `highest` e recomeçam.
fn check_digit(bytes: &[u8], highest: u32) -> u32 {
    let sum: u32 = bytes
        .iter()
        .rev()
        .zip((2..=highest).cycle())
        .map(|(byte, weight)| value(*byte) * weight)
        .sum();
    match sum % 11 {
        0 | 1 => 0,
        rest => 11 - rest,
    }
}

/// Só letras e números, em maiúsculas.
pub fn normalize(typed: &str) -> String {
    typed
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Kind, normalize};

    #[test]
    fn cpf_e_cnpj() {
        for (typed, kind) in [
            ("529.982.247-25", Some(Kind::Cpf)),
            ("111.444.777-35", Some(Kind::Cpf)),
            ("12.ABC.345/01DE-35", Some(Kind::Cnpj)),
            ("12.abc.345/01de-35", Some(Kind::Cnpj)),
            ("11.222.333/0001-81", Some(Kind::Cnpj)),
            // Um dígito trocado.
            ("529.982.247-26", None),
            ("529.982.247-15", None),
            ("12.ABC.345/01DE-36", None),
            ("11.222.333/0001-91", None),
            // Os dígitos fecham, mas ninguém tem estes números.
            ("111.111.111-11", None),
            ("00.000.000/0000-00", None),
            // Tamanho errado, ou letra onde só cabe número.
            ("", None),
            ("5299822472", None),
            ("11.222.333/0001-8", None),
            ("12.ABC.345/01DE-3A", None),
            ("529.982.24A-25", None),
            ("529.982.247-25é", None),
        ] {
            assert_eq!(Kind::of(&normalize(typed)), kind, "{typed}");
        }
    }

    #[test]
    fn normaliza_o_que_foi_digitado() {
        assert_eq!(normalize(" 12.abc.345/01de-35 "), "12ABC34501DE35");
        assert_eq!(normalize("---"), "");
    }
}
