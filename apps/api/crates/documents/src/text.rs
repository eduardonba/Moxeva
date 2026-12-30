//! Deixa imprimível o que a pessoa digitou.

/// Uma palavra maior que isto pode quebrar em qualquer ponto de `STEP` em `STEP` letras. As do
/// português são menores; passam disso os endereços de site e os códigos.
const LONG_WORD: usize = 24;
const STEP: usize = 6;
/// Espaço sem largura: a linha pode quebrar ali.
const BREAK: char = '\u{200b}';

/// Aplicado a todo texto antes de virar dado. O PDF não pode falhar nem sair com quadrados por
/// causa de um caractere que a fonte não desenha: emoji some, e o resto vira `?`.
pub(crate) fn printable(text: &str, covers: impl Fn(char) -> bool) -> String {
    breakable(&drawable(text, covers))
}

fn drawable(text: &str, covers: impl Fn(char) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    // Um emoji acabou de sair: o espaço que o separava do resto sobra.
    let mut gap = false;
    for c in text.chars() {
        // Tabulação e os espaços que a fonte não conhece.
        let space = c.is_whitespace() && !matches!(c, '\n' | '\r');
        let c = if space && (c.is_control() || !covers(c)) {
            ' '
        } else {
            c
        };
        match c {
            '\n' => {
                if gap {
                    out.truncate(out.trim_end_matches(' ').len());
                }
                out.push(c);
                gap = false;
            }
            '\r' => {}
            ' ' if gap && (out.is_empty() || out.ends_with([' ', '\n'])) => {}
            _ if invisible(c) => {}
            _ if covers(c) || c == ' ' => {
                out.push(c);
                gap = false;
            }
            _ if emoji(c) => gap = true,
            _ => {
                out.push_str(ligature(c).unwrap_or("?"));
                gap = false;
            }
        }
    }
    if gap {
        out.truncate(out.trim_end_matches(' ').len());
    }
    out
}

/// Controles, marcas de direção e o que só serve para combinar emojis.
fn invisible(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}' | '\u{20e3}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}'
            | '\u{e0000}'..='\u{e01ef}')
}

fn emoji(c: char) -> bool {
    matches!(c, 'ℹ' | '\u{2300}'..='\u{23ff}' | '▪' | '▫' | '▶' | '◀' | '◻'..='◾'
        | '\u{2600}'..='\u{27bf}' | '⤴' | '⤵' | '\u{2b00}'..='\u{2bff}' | '〰' | '〽' | '㊗' | '㊙'
        | '\u{1f000}'..='\u{1fbff}')
}

/// Letras que um PDF junta num desenho só, e que chegam assim quando alguém copia dele.
fn ligature(c: char) -> Option<&'static str> {
    Some(match c {
        'ﬀ' => "ff",
        'ﬁ' => "fi",
        'ﬂ' => "fl",
        'ﬃ' => "ffi",
        'ﬄ' => "ffl",
        'ﬅ' | 'ﬆ' => "st",
        _ => return None,
    })
}

fn breakable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for piece in text.split_inclusive(char::is_whitespace) {
        if piece.trim_end().chars().count() <= LONG_WORD {
            out.push_str(piece);
            continue;
        }
        for (index, c) in piece.chars().enumerate() {
            // Um acento separado da letra não vai para a outra linha.
            let accent = matches!(c, '\u{300}'..='\u{36f}');
            if index > 0 && index % STEP == 0 && !accent && !c.is_whitespace() {
                out.push(BREAK);
            }
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::printable;

    /// Uma fonte com o latim, o ✓ e mais nada.
    fn latin(text: &str) -> String {
        printable(text, |c| c < '\u{250}' || c == '✓')
    }

    #[test]
    fn emoji_some_sem_deixar_espaco_sobrando() {
        assert_eq!(latin("Festa 🎉 da Ana"), "Festa da Ana");
        assert_eq!(latin("🎉 Festa 👩🏽‍🍳❤️"), "Festa");
        assert_eq!(latin("Oi ⭐\nTchau ⏰"), "Oi\nTchau");
        assert_eq!(latin("Opção 1️⃣ ✓"), "Opção 1 ✓");
        assert_eq!(latin("ℹ️ Atenção ▫️ 〰️ ㊗️ ⤴️"), "Atenção");
        // O que a pessoa digitou com dois espaços continua assim.
        assert_eq!(latin("a  b"), "a  b");
    }

    #[test]
    fn letra_sem_desenho_vira_interrogacao() {
        assert_eq!(latin("山田"), "??");
        assert_eq!(latin("Ana 𠮷"), "Ana ?");
    }

    /// Comum em texto copiado de um PDF.
    #[test]
    fn letras_ligadas_se_separam() {
        assert_eq!(
            latin("deﬁnição ﬂor oﬃcina ﬀ ﬄ ﬅ ﬆ"),
            "definição flor officina ff ffl st st"
        );
    }

    #[test]
    fn o_que_nao_se_ve_nao_vira_interrogacao() {
        // Marca de ordem, direção do texto e controle; e um espaço que a fonte não conhece.
        assert_eq!(
            latin("\u{feff}a\u{202e}b\u{7}c\u{2003}d\te\r\nf"),
            "abc d e\nf"
        );
    }

    #[test]
    fn palavra_enorme_pode_quebrar() {
        let word = "a".repeat(24);
        assert_eq!(latin(&word), word);
        assert_eq!(
            latin(&"a".repeat(25)),
            format!("{}a", "aaaaaa\u{200b}".repeat(4))
        );
        // Cada palavra conta por si, também em linhas diferentes.
        let two = format!("{word} {word}\n{word}");
        assert_eq!(latin(&two), two);
    }
}
