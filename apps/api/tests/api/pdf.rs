//! PDF de orçamentos e propostas para quem é da empresa.
use std::time::Duration;

use api::shared::pdf::PdfQueue;
use axum::http::{Method, StatusCode, header};
use documents::{Sheet, SheetItem, render};
use serde_json::{Value, json};

use crate::{
    budgets::{Desk, UNKNOWN, content, id, three_items},
    common::{
        MATRIX,
        app::{Reply, TestApp},
        app_pool, unaudited_pool,
    },
    customers::with,
    proposals::day,
    tenant_logo::BLUE,
    tenant_profile::blank,
};

fn of_budget(budget: &Value) -> String {
    format!("/budgets/{}/pdf", id(budget))
}

pub fn of_proposal(proposal: &Value) -> String {
    format!("/proposals/{}/pdf", id(proposal))
}

/// O PDF, com o nome que o arquivo ganha.
pub fn file(reply: &Reply) -> (&str, &[u8]) {
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.headers[header::CONTENT_TYPE], "application/pdf");
    assert!(reply.bytes.starts_with(b"%PDF"), "{}", reply.bytes.len());
    let name = reply.headers[header::CONTENT_DISPOSITION].to_str().unwrap();
    (name, &reply.bytes)
}

pub fn attachment(name: &str) -> String {
    format!("attachment; filename=\"{name}\"")
}

impl Desk {
    /// O que foi auditado de PDFs.
    async fn exports(&self) -> Vec<(String, Value)> {
        let events = self.app.db.events(self.tenant.id).await;
        events
            .into_iter()
            .filter(|(action, ..)| action.ends_with(".exported"))
            .map(|(action, _, changes)| (action, changes))
            .collect()
    }

    /// Pedido de quem criou a empresa a outro servidor, no mesmo banco.
    async fn ask(&self, app: &TestApp, rest: &str) -> Reply {
        let path = format!("/v1/t/{}{rest}", self.tenant.slug);
        app.get(&path).session(&self.ana.session).await
    }
}

#[tokio::test]
async fn pdf_do_orcamento_e_da_proposta() {
    let desk = Desk::new().await;
    desk.paint_logo(BLUE).await;
    let budget = desk.offer("Reforma").await;
    let (first, _) = desk.plant(&budget, 1, "rejected").await;
    let (second, _) = desk.plant(&budget, 2, "sent").await;
    for (path, name) in [
        (of_budget(&budget), "orcamento-1.pdf"),
        (of_proposal(&first), "proposta-1.pdf"),
        (of_proposal(&second), "proposta-1-v2.pdf"),
    ] {
        assert_eq!(file(&desk.get(&path).await).0, attachment(name));
    }
    let number = json!({ "number": 1 });
    let event = |action: &str| (action.to_owned(), number.clone());
    assert_eq!(
        desk.exports().await,
        [
            event("budget.exported"),
            event("proposal.exported"),
            event("proposal.exported")
        ]
    );
}

#[tokio::test]
async fn toda_proposta_enviada_tem_pdf() {
    let desk = Desk::new().await;
    for state in ["viewed", "late", "approved", "expired", "canceled"] {
        let budget = desk.offer("Reforma").await;
        let (proposal, _) = desk.plant(&budget, 1, state).await;
        file(&desk.get(&of_proposal(&proposal)).await);
    }
}

/// Quem recebe o PDF adiante precisa ver que a proposta não vale mais. Compara com a folha montada
/// aqui, porque o texto dentro do arquivo vem comprimido.
#[tokio::test]
async fn pdf_diz_que_nao_vale_mais() {
    let desk = Desk::new().await;
    let on = |iso: String| {
        let mut parts: Vec<_> = iso.split('-').collect();
        parts.reverse();
        parts.join("/")
    };
    let (past, today) = (on(day(&desk, -1).await), on(day(&desk, 0).await));
    let future = on(day(&desk, 10).await);
    let expired = format!("Esta proposta venceu em {past}.");
    let canceled = format!("Esta proposta foi cancelada em {today} e não vale mais.");
    for (state, valid_until, notice) in [
        ("sent", &future, None),
        ("late", &past, Some(&expired)),
        ("expired", &past, Some(&expired)),
        ("canceled", &future, Some(&canceled)),
    ] {
        let budget = desk.offer("Reforma").await;
        let (proposal, _) = desk.plant(&budget, 1, state).await;
        let customer = budget["customer"]["name"].as_str().unwrap();
        let expected = Sheet {
            heading: format!("Proposta {}", budget["number"]),
            facts: vec![
                "Enviada em 01/01/2026".to_owned(),
                format!("Válida até {valid_until}"),
            ],
            notice: notice.cloned(),
            title: "Versão 1".to_owned(),
            company: vec!["Empresa de teste".to_owned()],
            customer: vec![customer.to_owned()],
            items: vec![SheetItem {
                name: "Instalação".to_owned(),
                description: Some("Com material\nincluso".to_owned()),
                quantity: "1,5 hora".to_owned(),
                unit_price: "R$\u{a0}33,33".to_owned(),
                discount: Some("10%".to_owned()),
                total: "R$\u{a0}45,00".to_owned(),
            }],
            totals: vec![("Total".to_owned(), "R$\u{a0}45,00".to_owned())],
            closing: Some(("Condições".to_owned(), "Condições próprias".to_owned())),
            ..Sheet::default()
        };
        let reply = desk.get(&of_proposal(&proposal)).await;
        assert!(file(&reply).1 == render(&expected).unwrap(), "{state}");
    }
}

#[tokio::test]
async fn titulo_nao_vai_para_o_nome_do_arquivo() {
    let desk = Desk::new().await;
    let budget = desk.offer("Loja \"A\" / B\r\nX-Outro: 1").await;
    let reply = desk.get(&of_budget(&budget)).await;
    assert_eq!(file(&reply).0, attachment("orcamento-1.pdf"));
    assert!(!reply.headers.contains_key("x-outro"));
}

#[tokio::test]
async fn pdf_de_outra_empresa() {
    let (desk, other) = (Desk::new().await, Desk::new().await);
    let budget = other.offer("Reforma").await;
    let (proposal, _) = other.plant(&budget, 1, "sent").await;
    for rest in [of_budget(&budget), of_proposal(&proposal)] {
        // Pelo endereço dela e, com o identificador dela, pelo meu.
        for reply in [
            other
                .call_as(&desk.ana.session, Method::GET, &rest, None)
                .await,
            desk.get(&rest).await,
        ] {
            assert_eq!(reply.problem(), (404, "not-found"), "{rest}");
        }
    }
    assert!(desk.exports().await.is_empty() && other.exports().await.is_empty());
}

#[tokio::test]
async fn rascunho_nao_tem_pdf() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let draft = desk.draft(&budget).await;
    let reply = desk.get(&of_proposal(&draft)).await;
    assert_eq!(reply.problem(), (409, "proposal-draft"));
    assert!(desk.exports().await.is_empty());
}

/// O mesmo conteúdo dá sempre o mesmo arquivo: por isso dá para comparar os bytes.
#[tokio::test]
async fn aprovado_exporta_o_que_foi_aprovado() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let data = with(content(&budget), "notes", "Notas do envio");
    let budget = desk.save(&budget, data).await;
    let path = of_budget(&budget);
    let before = desk.get(&path).await;
    let (_, token) = desk.sent(&budget).await;

    let data = with(content(&budget), "items", three_items());
    let data = with(with(data, "title", "Outro título"), "notes", "Outras");
    desk.save(&budget, data).await;
    let mut tx = desk.app.db.context(Some(desk.tenant.id), None).await;
    let renamed = sqlx::query("UPDATE customers SET name = 'Outro nome'")
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(renamed.rows_affected(), 1);
    tx.commit().await.unwrap();
    let profile = with(blank(), "phone", "(11) 98765-4321");
    assert_eq!(desk.put_profile(profile).await.status, StatusCode::OK);
    let changed = desk.get(&path).await;
    assert!(
        file(&changed) != file(&before),
        "sem aprovação, vale o atual"
    );

    let body = json!({
        "token": token.expose(), "decision": "approved", "name": "Maria", "note": null,
    });
    let answer = desk.app.post("/v1/public/proposals/answer", body).await;
    assert_eq!(answer.status, StatusCode::OK, "{:?}", answer.body);
    let after = desk.get(&path).await;
    assert!(file(&after) == file(&before), "não é o que foi aprovado");
}

#[tokio::test]
async fn todas_as_funcoes_exportam() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (proposal, _) = desk.plant(&budget, 1, "sent").await;
    for (role, _) in MATRIX {
        let person = desk.app.joins(&desk.tenant, role).await;
        for path in [of_budget(&budget), of_proposal(&proposal)] {
            let reply = desk.call_as(&person.session, Method::GET, &path, None);
            file(&reply.await);
        }
    }
}

#[tokio::test]
async fn sem_vaga_da_503_e_nao_registra() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let full = TestApp::with(|state| state.pdf = PdfQueue::new(0, Duration::from_millis(10))).await;
    let reply = desk.ask(&full, &of_budget(&budget)).await;
    assert_eq!(reply.problem(), (503, "busy"));
    assert!(reply.headers.contains_key(header::RETRY_AFTER));
    assert!(desk.exports().await.is_empty());
}

#[tokio::test]
async fn gerar_nao_prende_conexao() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (proposal, _) = desk.plant(&budget, 1, "sent").await;
    // Uma conexão só, e um PDF que espera muito mais do que os outros pedidos.
    let app = TestApp::with(|state| {
        state.db = app_pool(1);
        state.pdf = PdfQueue::new(0, Duration::from_secs(120));
    })
    .await;
    for path in [of_budget(&budget), of_proposal(&proposal)] {
        let others = async {
            for _ in 0..10 {
                let reply = tokio::time::timeout(Duration::from_secs(30), desk.ask(&app, "")).await;
                assert_eq!(reply.expect("sem conexão livre").status, StatusCode::OK);
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        };
        tokio::select! {
            reply = desk.ask(&app, &path) => panic!("{path} não esperou: {}", reply.status),
            () = others => {}
        }
    }
}

#[tokio::test]
async fn limite_por_pessoa() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let bia = desk.app.joins(&desk.tenant, "viewer").await;
    let missing = format!("/budgets/{UNKNOWN}/pdf");
    for _ in 0..20 {
        assert_eq!(desk.get(&missing).await.problem(), (404, "not-found"));
    }
    // O limite é da pessoa, e as duas rotas gastam o mesmo.
    for path in [of_budget(&budget), format!("/proposals/{UNKNOWN}/pdf")] {
        let reply = desk.get(&path).await;
        assert_eq!(reply.problem(), (429, "rate-limited"));
        assert!(reply.headers.contains_key(header::RETRY_AFTER));
    }
    let path = of_budget(&budget);
    let reply = desk.call_as(&bia.session, Method::GET, &path, None);
    file(&reply.await);
}

#[tokio::test]
async fn exportar_e_auditoria_andam_juntos() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (proposal, _) = desk.plant(&budget, 1, "sent").await;
    desk.app.db.break_audit().await;
    let broken = TestApp::with(|state| state.db = unaudited_pool()).await;
    for path in [of_budget(&budget), of_proposal(&proposal)] {
        let reply = desk.ask(&broken, &path).await;
        assert_eq!(reply.problem(), (500, "internal-error"));
        assert!(!reply.text.contains("%PDF"));
    }
}

#[tokio::test]
async fn identificador_malformado_nao_existe() {
    let desk = Desk::new().await;
    for rest in ["/budgets/abc/pdf", "/proposals/abc/pdf"] {
        assert_eq!(desk.get(rest).await.problem(), (404, "not-found"));
    }
}
