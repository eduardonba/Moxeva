//! Textos dos e-mails. Toda mensagem tem versão em HTML e em texto, com o mesmo conteúdo.

use uuid::Uuid;

use super::Mail;
use crate::{
    modules::{proposals::Decision, tenants::Role},
    shared::token::Token,
};

/// Conteúdo pronto, ainda sem destinatário.
pub struct MailContent {
    kind: &'static str,
    subject: &'static str,
    html: String,
    text: String,
}

impl MailContent {
    pub fn to(self, address: impl Into<String>) -> Mail {
        Mail {
            kind: self.kind,
            to: address.into(),
            subject: self.subject.to_owned(),
            html: self.html,
            text: self.text,
        }
    }
}

/// Não recebe nada digitado por quem pediu: o e-mail não pode virar veículo de spam.
pub fn signup(origin: &str, token: &Token) -> MailContent {
    render(&Template {
        kind: "signup",
        subject: "Confirme seu e-mail no Moxeva",
        paragraphs: &[
            "Falta só um passo para criar sua conta: confirme que este e-mail é seu e escolha uma senha.",
        ],
        action: (
            "Confirmar e-mail",
            &format!("{origin}/cadastro/confirmar?token={}", token.expose()),
        ),
        closing: "O link vale por 24 horas e só funciona uma vez. Se não foi você, ignore esta mensagem: nenhuma conta será criada.",
    })
}

pub fn already_registered(origin: &str) -> MailContent {
    render(&Template {
        kind: "already_registered",
        subject: "Você já tem uma conta no Moxeva",
        paragraphs: &[
            "Recebemos um pedido de cadastro com este e-mail, mas ele já tem uma conta.",
            "Para entrar, use sua senha. Se não lembra dela, escolha \"Esqueci minha senha\" na tela de entrada.",
        ],
        action: ("Entrar", &format!("{origin}/entrar")),
        closing: "Se não foi você, ignore esta mensagem: nada mudou na sua conta.",
    })
}

pub fn password_reset(origin: &str, token: &Token) -> MailContent {
    render(&Template {
        kind: "password_reset",
        subject: "Crie uma nova senha no Moxeva",
        paragraphs: &["Recebemos um pedido para criar uma nova senha para a sua conta."],
        action: (
            "Criar nova senha",
            &format!("{origin}/recuperar-senha/nova?token={}", token.expose()),
        ),
        closing: "O link vale por 30 minutos e só funciona uma vez. Se não foi você, ignore esta mensagem: sua senha continua a mesma.",
    })
}

pub fn password_changed(origin: &str) -> MailContent {
    render(&Template {
        kind: "password_changed",
        subject: "Sua senha do Moxeva foi alterada",
        paragraphs: &[
            "A senha da sua conta acabou de ser alterada e os outros dispositivos foram desconectados.",
        ],
        action: ("Recuperar o acesso", &format!("{origin}/recuperar-senha")),
        closing: "Se foi você, não precisa fazer nada. Se não foi, crie uma nova senha agora pelo botão acima.",
    })
}

/// O assunto é fixo: com o nome da empresa nele, o convite serviria de propaganda na caixa de quem
/// nem abriu a mensagem.
pub fn invitation(
    origin: &str,
    token: &Token,
    tenant: &str,
    inviter: &str,
    role: Role,
) -> MailContent {
    render(&Template {
        kind: "invitation",
        subject: "Você recebeu um convite no Moxeva",
        paragraphs: &[
            &format!(
                "{inviter} convidou você para a empresa \"{tenant}\", com a função {}.",
                role.label()
            ),
            "Abra o convite para aceitar. Se ainda não tem uma conta, você cria uma na mesma página.",
        ],
        action: (
            "Ver convite",
            &format!("{origin}/convite?token={}", token.expose()),
        ),
        closing: "O link vale por 7 dias e só funciona uma vez. Se você não esperava este convite, ignore esta mensagem: nada muda sem o seu aceite.",
    })
}

/// Só número e resultado: o nome e o motivo vêm de quem tem o link, que pode ser qualquer um.
pub fn proposal_answered(
    origin: &str,
    slug: &str,
    id: Uuid,
    number: i32,
    decision: Decision,
) -> MailContent {
    let (subject, result) = match decision {
        Decision::Approved => ("Sua proposta foi aprovada", "aprovada"),
        Decision::Rejected => ("Sua proposta foi recusada", "recusada"),
    };
    render(&Template {
        kind: "proposal_answered",
        subject,
        paragraphs: &[&format!("A proposta {number} foi {result} pelo link.")],
        action: ("Ver proposta", &format!("{origin}/t/{slug}/propostas/{id}")),
        closing: "Você recebeu este aviso porque enviou a proposta.",
    })
}

struct Template<'a> {
    kind: &'static str,
    subject: &'static str,
    paragraphs: &'a [&'a str],
    /// Rótulo do botão e endereço.
    action: (&'a str, &'a str),
    closing: &'a str,
}

fn render(template: &Template<'_>) -> MailContent {
    let (label, url) = template.action;
    let text = format!(
        "{}\n\n{label}: {url}\n\n{}\n\nMoxeva Gestão comercial\n",
        template.paragraphs.join("\n\n"),
        template.closing,
    );

    let paragraphs: String = template
        .paragraphs
        .iter()
        .map(|paragraph| {
            format!(
                "<p style=\"margin:0 0 16px\">{}</p>",
                escape_html(paragraph)
            )
        })
        .collect();
    let (subject, label, url, closing) = (
        escape_html(template.subject),
        escape_html(label),
        escape_html(url),
        escape_html(template.closing),
    );
    let html = format!(
        r#"<!doctype html>
<html lang="pt-BR">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>{subject}</title></head>
<body style="margin:0;background:#f5f5f4;color:#1c1917;font-family:Inter,Segoe UI,Arial,sans-serif;font-size:16px;line-height:24px">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0"><tr><td align="center" style="padding:32px 16px">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="max-width:520px;background:#ffffff;border:1px solid #e7e5e4;border-radius:8px"><tr><td style="padding:32px">
<p style="margin:0 0 24px;font-weight:600">Moxeva</p>
<h1 style="margin:0 0 16px;font-size:20px;line-height:28px">{subject}</h1>
{paragraphs}
<p style="margin:24px 0"><a href="{url}" style="display:inline-block;padding:10px 16px;background:#2f6bc4;color:#ffffff;border-radius:6px;font-weight:600;text-decoration:none">{label}</a></p>
<p style="margin:0 0 16px;color:#57534e;font-size:14px;line-height:20px">{closing}</p>
<p style="margin:0;color:#57534e;font-size:14px;line-height:20px;word-break:break-all">Se o botão não funcionar, copie este endereço: {url}</p>
</td></tr></table>
<p style="margin:16px 0 0;color:#57534e;font-size:12px;line-height:16px">Moxeva Gestão comercial</p>
</td></tr></table>
</body>
</html>
"#
    );
    MailContent {
        kind: template.kind,
        subject: template.subject,
        html,
        text,
    }
}

pub fn escape_html(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len());
    for c in raw.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{
        already_registered, escape_html, invitation, password_changed, password_reset, signup,
    };
    use crate::{modules::tenants::Role, shared::token::Token};

    const ORIGIN: &str = "https://app.moxeva.example";

    #[test]
    fn links_apontam_para_o_app() {
        let token = Token::generate().unwrap();
        let raw = token.expose();
        let cases = [
            (
                signup(ORIGIN, &token),
                format!("{ORIGIN}/cadastro/confirmar?token={raw}"),
            ),
            (
                password_reset(ORIGIN, &token),
                format!("{ORIGIN}/recuperar-senha/nova?token={raw}"),
            ),
            (
                invitation(ORIGIN, &token, "Ateliê", "Ana", Role::Sales),
                format!("{ORIGIN}/convite?token={raw}"),
            ),
            (already_registered(ORIGIN), format!("{ORIGIN}/entrar")),
            (
                password_changed(ORIGIN),
                format!("{ORIGIN}/recuperar-senha"),
            ),
        ];
        for (content, link) in cases {
            assert!(content.html.contains(&format!("href=\"{link}\"")), "{link}");
            assert!(content.text.contains(&link), "{link}");
        }
    }

    #[test]
    fn convite_escapa_os_nomes() {
        let token = Token::generate().unwrap();
        let mail = invitation(ORIGIN, &token, "<b>A&B</b>", "<i>Ana</i>", Role::Sales).to("x");
        assert_eq!(mail.subject, "Você recebeu um convite no Moxeva");
        assert!(
            mail.html.contains("&lt;b&gt;A&amp;B&lt;/b&gt;"),
            "{}",
            mail.html
        );
        assert!(
            mail.html.contains("&lt;i&gt;Ana&lt;/i&gt;"),
            "{}",
            mail.html
        );
        assert!(!mail.html.contains("<b>") && !mail.html.contains("<i>"));
        assert!(
            mail.text.contains("\"<b>A&B</b>\", com a função Vendas"),
            "{}",
            mail.text
        );
    }

    #[test]
    fn html_e_escapado() {
        assert_eq!(
            escape_html("<script>\"&'"),
            "&lt;script&gt;&quot;&amp;&#39;"
        );
    }
}
