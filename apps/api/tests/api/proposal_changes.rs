//! Envio, link, cancelamento e resposta registrada pela empresa.
use std::sync::Arc;

use api::{
    app::Settings,
    modules::tenants::ProposalLinkTx,
    shared::{secret::Secret, token::Token},
};
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::{Postgres, Transaction};
use tokio::sync::Notify;

use crate::{
    budgets::{Desk, content, hold, id, three_items},
    common::{
        app::{AUDIT_IP_KEY, ORIGIN, Reply, TestApp},
        unaudited_pool,
    },
    customers::{CNPJ, customer, with},
    proposals::{STATES, assert_no_link, day, texts},
    tenant_profile::blank,
};

const CLOSED: (u16, &str) = (409, "proposal-closed");

/// O link que veio numa resposta.
pub fn link_of(reply: &Reply) -> Token {
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let url = reply.body["url"].as_str().unwrap();
    let token = url.strip_prefix(&format!("{ORIGIN}/p/")).unwrap();
    Token::parse(token).unwrap()
}

/// Tipos dos eventos, do mais novo para o mais antigo.
fn events(proposal: &Value) -> Vec<&str> {
    let events = proposal["events"].as_array().unwrap();
    events
        .iter()
        .map(|event| event["type"].as_str().unwrap())
        .collect()
}

impl Desk {
    /// Rascunho novo, com validade daqui a 10 dias.
    pub async fn ready(&self, budget: &Value) -> Value {
        let draft = self.draft(budget).await;
        let data = with(texts(&draft), "valid_until", day(self, 10).await);
        let reply = self.put_proposal(&draft, data).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        reply.body
    }

    /// Envia com as revisões que vieram com esta proposta.
    pub async fn send(&self, proposal: &Value) -> Reply {
        let body = json!({
            "revision": proposal["revision"], "budget_revision": proposal["budget_revision"],
        });
        self.on(proposal, "send", Some(body)).await
    }

    /// Proposta nova já enviada, e o link dela.
    pub async fn sent(&self, budget: &Value) -> (Value, Token) {
        let draft = self.ready(budget).await;
        let token = link_of(&self.send(&draft).await);
        (self.proposal(&draft).await, token)
    }

    /// `POST` numa ação da proposta.
    pub async fn on(&self, proposal: &Value, action: &str, body: Option<Value>) -> Reply {
        let rest = format!("/proposals/{}/{action}", id(proposal));
        self.call(Method::POST, &rest, body).await
    }

    pub async fn link(&self, proposal: &Value) -> Reply {
        self.get(&format!("/proposals/{}/link", id(proposal))).await
    }

    pub async fn answers(&self, proposal: &Value, decision: &str, note: Option<&str>) -> Reply {
        let body = json!({ "decision": decision, "note": note });
        self.on(proposal, "answer", Some(body)).await
    }

    /// Situação e documento que quem tem o link alcança.
    async fn opens(&self, token: &Token) -> Option<(String, Option<String>)> {
        let tx = ProposalLinkTx::begin(&self.app.db.app, token)
            .await
            .unwrap();
        tx.map(|tx| {
            let found = tx.proposal();
            (found.state.key().to_owned(), found.document.clone())
        })
    }

    /// Outro servidor sobre o mesmo banco.
    async fn call_on(
        &self,
        app: &TestApp,
        method: Method,
        rest: &str,
        body: Option<Value>,
    ) -> Reply {
        let path = format!("/v1/t/{}{rest}", self.tenant.slug);
        app.call(method, &path, body)
            .session(&self.ana.session)
            .await
    }

    /// Prende o orçamento, põe os dois pedidos na fila nesta ordem e solta.
    async fn in_order<A, B>(
        &self,
        budget: &Value,
        first: impl Future<Output = A>,
        second: impl Future<Output = B>,
    ) -> (A, B) {
        let mut gate = self.app.db.as_owner(&self.tenant).await;
        hold(
            &mut gate,
            "SELECT 1 FROM budgets WHERE id = $1 FOR UPDATE",
            budget,
        )
        .await;
        self.queue(gate, first, second).await
    }

    /// Espera o primeiro parar na trava antes de chamar o segundo.
    pub async fn queue<A, B>(
        &self,
        mut gate: Transaction<'static, Postgres>,
        first: impl IntoFuture<Output = A>,
        second: impl IntoFuture<Output = B>,
    ) -> (A, B) {
        let first_waits = Notify::new();
        let after = async {
            first_waits.notified().await;
            second.into_future().await
        };
        let release = async {
            self.app.db.wait_blocked(&mut gate, 1).await;
            first_waits.notify_one();
            self.app.db.wait_blocked(&mut gate, 2).await;
            gate.commit().await.unwrap();
        };
        let (first, second, ()) = tokio::join!(first.into_future(), after, release);
        (first, second)
    }
}

#[tokio::test]
async fn enviar_congela_tudo() {
    let desk = Desk::new().await;
    let company = with(with(customer("Ótica"), "kind", "company"), "document", CNPJ);
    let owner = desk.add("/customers", company.clone()).await;
    let budget = json!({ "customer_id": owner["id"], "title": "Reforma" });
    let budget = desk.add("/budgets", budget).await;
    let data = with(content(&budget), "items", three_items());
    let budget = desk.save(&budget, data).await;
    let draft = desk.ready(&budget).await;
    let reply = desk.send(&draft).await;
    let token = link_of(&reply);
    assert_eq!(reply.headers["cache-control"], "no-store");

    let sent = desk.proposal(&draft).await;
    assert_eq!(sent["state"], "sent");
    assert_eq!(sent["document"]["sent_on"], json!(day(&desk, 0).await));
    let expected = with(draft["document"].clone(), "sent_on", day(&desk, 0).await);
    assert_eq!(sent["document"], expected, "a folha enviada é a da prévia");
    assert_eq!(events(&sent), ["sent"]);
    assert_eq!(sent["events"][0]["by"], "owner");
    let before = desk.opens(&token).await.unwrap();

    let data = with(content(&budget), "items", json!([]));
    desk.save(&budget, with(data, "title", "Outro")).await;
    let renamed = with(company, "name", "Nome novo");
    let renamed = json!({ "revision": 1, "customer": renamed });
    let path = format!("/customers/{}", id(&owner));
    let reply = desk.call(Method::PUT, &path, Some(renamed)).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    desk.put_profile(with(blank(), "legal_name", "Razão nova"))
        .await;
    assert_eq!(desk.opens(&token).await.unwrap(), before);
    assert_eq!(desk.proposal(&draft).await["document"], sent["document"]);
    let changes = json!({ "number": 1, "version": 1, "total": "80.03" });
    assert_eq!(
        desk.proposal_events().await.last(),
        Some(&("proposal.sent".to_owned(), changes))
    );
}

#[tokio::test]
async fn enviar_confere_as_duas_revisoes() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (first, token) = desk.sent(&budget).await;
    let draft = desk.ready(&budget).await;
    let data = with(content(&budget), "notes", "Mudou");
    desk.save(&budget, data).await;
    let before = desk.stored().await;
    assert_eq!(desk.send(&draft).await.problem(), (409, "stale"));
    assert_eq!(desk.stored().await, before);

    let current = desk.proposal(&draft).await;
    let changed = with(texts(&current), "terms", "Outras");
    let reply = desk.put_proposal(&current, changed).await;
    assert_eq!(desk.send(&current).await.problem(), (409, "stale"));
    assert_eq!(desk.proposal(&first).await["state"], "sent");
    assert!(desk.opens(&token).await.is_some());
    link_of(&desk.send(&reply.body).await);
}

#[tokio::test]
async fn o_que_falta_para_enviar() {
    let desk = Desk::new().await;
    let empty = desk.budget("Sem itens").await;
    let draft = desk.draft(&empty).await;
    let errors = desk.send(&draft).await.field_errors();
    assert_eq!(errors.len(), 2);
    assert_eq!(errors["items"], "required");
    assert_eq!(errors["valid_until"], "required");

    let year: i32 =
        sqlx::query_scalar("SELECT (app_today() + interval '1 year')::date - app_today()")
            .fetch_one(&desk.app.db.app)
            .await
            .unwrap();
    for (days, code) in [
        (-1, Some("past")),
        (0, None),
        (year, None),
        (year + 1, Some("too_far")),
    ] {
        let budget = desk.offer("Reforma").await;
        let draft = desk.draft(&budget).await;
        let data = with(texts(&draft), "valid_until", day(&desk, days).await);
        let draft = desk.put_proposal(&draft, data).await.body;
        let reply = desk.send(&draft).await;
        match code {
            Some(code) => {
                let errors = reply.field_errors();
                assert_eq!(errors.len(), 1, "{days}");
                assert_eq!(errors["valid_until"], code, "{days}");
            }
            None => assert_eq!(reply.status, StatusCode::OK, "{days}: {:?}", reply.body),
        }
    }
}

#[tokio::test]
async fn total_zero_pode_ser_enviado() {
    let desk = Desk::new().await;
    let budget = desk.budget("Cortesia").await;
    let free = with(three_items()[0].clone(), "unit_price", "0.00");
    let free = with(free, "discount", Value::Null);
    let budget = desk
        .save(&budget, with(content(&budget), "items", json!([free])))
        .await;
    let (sent, _) = desk.sent(&budget).await;
    assert_eq!(sent["document"]["total"], "0.00");
}

#[tokio::test]
async fn versao_nova_encerra_a_anterior() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (first, old) = desk.sent(&budget).await;
    let draft = desk.ready(&budget).await;
    assert_eq!(draft["live"], json!({ "version": 1, "state": "sent" }));
    let new = link_of(&desk.send(&draft).await);
    let first = desk.proposal(&first).await;
    assert_eq!(first["state"], "canceled");
    assert_eq!(events(&first), ["superseded", "sent"]);
    assert!(first["closed_at"].is_string());
    assert!(desk.opens(&old).await.is_none());
    assert!(desk.opens(&new).await.is_some());
    let changes = json!({ "number": 1, "version": 2, "total": "45.00", "replaced": 1 });
    assert_eq!(
        desk.proposal_events().await.last(),
        Some(&("proposal.sent".to_owned(), changes))
    );

    // Vencida pela data: não foi cancelada por ninguém, e o link ainda diz que venceu.
    let budget = desk.offer("Vencida").await;
    let (late, old) = desk.plant(&budget, 1, "late").await;
    let shown = desk.proposal(&late).await;
    desk.sent(&budget).await;
    let after = desk.proposal(&late).await;
    assert_eq!(after["state"], "expired");
    assert_eq!(after["closed_at"], shown["closed_at"]);
    assert_eq!(events(&after), ["expired"]);
    assert_eq!(desk.opens(&old).await, Some(("expired".to_owned(), None)));
    let (_, changes) = desk.proposal_events().await.pop().unwrap();
    assert!(changes.get("replaced").is_none());
}

#[tokio::test]
async fn recusada_nao_impede_versao_nova() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (first, _) = desk.sent(&budget).await;
    desk.answers(&first, "rejected", None).await;
    let (second, _) = desk.sent(&budget).await;
    assert_eq!(second["version"], 2);
    assert_eq!(desk.proposal(&first).await["state"], "rejected");
}

#[tokio::test]
async fn aprovada_impede_o_envio() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (first, _) = desk.sent(&budget).await;
    let draft = desk.ready(&budget).await;
    desk.answers(&first, "approved", None).await;
    let reply = desk.send(&draft).await;
    assert_eq!(reply.problem(), (409, "already-approved"));
    assert_eq!(desk.proposal(&draft).await["state"], "draft");
}

#[tokio::test]
async fn link_copiado_e_o_mesmo() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let draft = desk.ready(&budget).await;
    let sent = desk.send(&draft).await;
    let token = link_of(&sent);
    for _ in 0..2 {
        assert_eq!(desk.link(&draft).await.body, sent.body);
    }
    let restarted = TestApp::new().await;
    let rest = format!("/proposals/{}/link", id(&draft));
    let reply = desk.call_on(&restarted, Method::GET, &rest, None).await;
    assert_eq!(reply.body, sent.body);
    assert!(desk.opens(&token).await.is_some());
}

#[tokio::test]
async fn chave_trocada() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, token) = desk.sent(&budget).await;
    let other = TestApp::with(|state| {
        state.settings = Arc::new(Settings {
            app_origin: ORIGIN.into(),
            audit_ip_key: Secret::new(AUDIT_IP_KEY),
            share_link_key: Secret::new("outra chave, também com mais de 32"),
        });
    })
    .await;
    let rest = format!("/proposals/{}/link", id(&sent));
    let reply = desk.call_on(&other, Method::GET, &rest, None).await;
    assert_eq!(reply.problem(), (409, "link-key-changed"));
    assert!(
        desk.opens(&token).await.is_some(),
        "o cliente continua abrindo"
    );
    let replaced = desk.call_on(&other, Method::POST, &rest, None).await;
    let new = link_of(&replaced);
    let copied = desk.call_on(&other, Method::GET, &rest, None).await;
    assert_eq!(copied.body, replaced.body);
    assert!(desk.opens(&new).await.is_some());
}

#[tokio::test]
async fn trocar_o_link() {
    let desk = Desk::new().await;
    for state in STATES {
        let budget = desk.offer("Reforma").await;
        let (planted, old) = desk.plant(&budget, 1, state).await;
        let before = desk.proposal(&planted).await;
        let seen = desk.opens(&old).await;
        let reply = desk.on(&planted, "link", None).await;
        if !["sent", "viewed", "approved", "rejected"].contains(&state) {
            assert_eq!(reply.problem(), CLOSED, "{state}");
            assert_eq!(desk.link(&planted).await.problem(), CLOSED, "{state}");
            continue;
        }
        let new = link_of(&reply);
        assert_eq!(desk.link(&planted).await.body, reply.body);
        assert!(desk.opens(&old).await.is_none(), "{state}");
        assert_eq!(desk.opens(&new).await, seen, "{state}");
        let after = desk.proposal(&planted).await;
        assert_eq!(events(&after), ["link_replaced"]);
        assert_eq!(with(after, "events", json!([])), before, "{state}");
    }
    let replaced = desk.proposal_events().await;
    assert_eq!(replaced.len(), 4);
    let changes = json!({ "number": 2, "version": 1 });
    assert_eq!(replaced[0], ("proposal.link_replaced".to_owned(), changes));
}

#[tokio::test]
async fn cancelar() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, token) = desk.sent(&budget).await;
    assert_eq!(desk.on(&sent, "cancel", None).await.status, 204);
    assert!(desk.opens(&token).await.is_none());
    let after = desk.proposal(&sent).await;
    assert_eq!(after["state"], "canceled");
    assert_eq!(events(&after), ["canceled", "sent"]);
    assert!(after["closed_at"].is_string());
    let changes = json!({ "number": 1, "version": 1 });
    let events = desk.proposal_events().await;
    let canceled = ("proposal.canceled".to_owned(), changes);
    assert_eq!(events.last(), Some(&canceled));
    assert_eq!(desk.on(&sent, "cancel", None).await.problem(), CLOSED);
    assert_eq!(desk.proposal_events().await, events);

    for state in ["draft", "late", "approved", "rejected", "expired"] {
        let budget = desk.offer("Reforma").await;
        let (planted, _) = desk.plant(&budget, 1, state).await;
        let reply = desk.on(&planted, "cancel", None).await;
        assert_eq!(reply.problem(), CLOSED, "{state}");
    }
}

#[tokio::test]
async fn empresa_registra_a_resposta() {
    let desk = Desk::new().await;
    for (decision, note, stored) in [
        ("approved", None, Value::Null),
        ("approved", Some(" Por telefone "), json!("Por telefone")),
        ("rejected", None, Value::Null),
        ("rejected", Some("Achou\r\ncaro"), json!("Achou\ncaro")),
    ] {
        let budget = desk.offer("Reforma").await;
        let (sent, token) = desk.sent(&budget).await;
        let reply = desk.answers(&sent, decision, note).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
        let after = desk.proposal(&sent).await;
        assert_eq!(after["state"], decision);
        let answer = json!({
            "decision": decision, "by_client": false, "name": "owner", "note": stored,
            "at": after["closed_at"],
        });
        assert_eq!(after["answer"], answer);
        assert_eq!(events(&after), [decision, "sent"]);
        assert_eq!(after["events"][0]["by"], "owner");
        assert_eq!(desk.opens(&token).await.unwrap().0, decision);
        let audited = (
            "proposal.answered".to_owned(),
            json!({ "decision": decision }),
        );
        assert_eq!(desk.proposal_events().await.last(), Some(&audited));
        assert_eq!(
            desk.answers(&sent, "approved", None).await.problem(),
            CLOSED
        );
    }
    assert!(desk.app.mails(&desk.ana.email).await.is_empty());

    for state in ["draft", "late", "canceled"] {
        let budget = desk.offer("Reforma").await;
        let (planted, _) = desk.plant(&budget, 1, state).await;
        let reply = desk.answers(&planted, "approved", None).await;
        assert_eq!(reply.problem(), CLOSED, "{state}");
    }
    let budget = desk.offer("Reforma").await;
    let (sent, _) = desk.sent(&budget).await;
    let reply = desk.answers(&sent, "sent", None).await;
    assert_eq!(reply.problem(), (422, "validation"));
    let long = "é".repeat(1_001);
    let reply = desk.answers(&sent, "rejected", Some(&long)).await;
    assert_eq!(reply.field_errors()["note"], "too_long");
}

/// As cinco rotas desta parte, com o corpo certo.
fn calls(proposal: &Value) -> Vec<(Method, String, Option<Value>)> {
    let on = |action: &str| format!("/proposals/{}/{action}", id(proposal));
    let revisions = json!({
        "revision": proposal["revision"], "budget_revision": proposal["budget_revision"],
    });
    let answer = json!({ "decision": "approved", "note": null });
    vec![
        (Method::POST, on("send"), Some(revisions)),
        (Method::GET, on("link"), None),
        (Method::POST, on("link"), None),
        (Method::POST, on("answer"), Some(answer)),
        (Method::POST, on("cancel"), None),
    ]
}

#[tokio::test]
async fn leitura_nao_recebe_link() {
    let desk = Desk::new().await;
    let reader = desk.app.joins(&desk.tenant, "viewer").await;
    let budget = desk.offer("Reforma").await;
    let (sent, _) = desk.sent(&budget).await;
    let before = desk.stored().await;
    for (method, rest, body) in calls(&sent) {
        let reply = desk.call_as(&reader.session, method, &rest, body).await;
        assert_eq!(reply.problem(), (403, "forbidden"), "{rest}");
        assert_no_link(&reply);
    }
    assert_eq!(desk.stored().await, before);
}

#[tokio::test]
async fn proposta_enviada_de_outra_empresa_nao_existe() {
    let (desk, other) = (Desk::new().await, Desk::new().await);
    let budget = desk.offer("Reforma").await;
    let (sent, _) = desk.sent(&budget).await;
    let before = desk.stored().await;
    for (method, rest, body) in calls(&sent) {
        let theirs = other.call(method.clone(), &rest, body.clone()).await;
        assert_eq!(theirs.problem(), (404, "not-found"), "{method} {rest}");
        let invented = rest.replace(id(&sent), crate::budgets::UNKNOWN);
        let invented = other.call(method, &invented, body).await;
        assert_eq!(theirs.fingerprint(), invented.fingerprint());
    }
    assert_eq!(desk.stored().await, before);
}

#[tokio::test]
async fn envio_e_auditoria_andam_juntos() {
    let desk = Desk::new().await;
    desk.app.db.break_audit().await;
    let broken = TestApp::with(|state| state.db = unaudited_pool()).await;
    let budget = desk.offer("Reforma").await;
    let (sent, _) = desk.sent(&budget).await;
    let draft = desk.ready(&budget).await;
    let before = desk.stored().await;
    let mut calls = [calls(&draft), calls(&sent)].concat();
    // Do rascunho, só o envio. Da enviada, o que muda algo.
    calls.drain(1..6);
    calls.retain(|(method, ..)| method == Method::POST);
    assert_eq!(calls.len(), 4);
    for (method, rest, body) in calls {
        let reply = desk.call_on(&broken, method, &rest, body).await;
        assert_eq!(reply.problem(), (500, "internal-error"), "{rest}");
        assert_no_link(&reply);
    }
    assert_eq!(desk.stored().await, before);
}

#[tokio::test]
async fn dois_envios_ao_mesmo_tempo() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let draft = desk.ready(&budget).await;
    let (one, two) = desk
        .in_order(&budget, desk.send(&draft), desk.send(&draft))
        .await;
    let token = link_of(&one);
    assert_eq!(two.problem(), (409, "not-draft"));
    assert_eq!(events(&desk.proposal(&draft).await), ["sent"]);
    assert!(desk.opens(&token).await.is_some());
}

#[tokio::test]
async fn editar_o_orcamento_enquanto_envia() {
    let desk = Desk::new().await;
    // O envio primeiro: a edição passa, e fica para a versão seguinte.
    let budget = desk.offer("Reforma").await;
    let draft = desk.ready(&budget).await;
    let edited = with(content(&budget), "items", three_items());
    let (sent, saved) = desk
        .in_order(
            &budget,
            desk.send(&draft),
            desk.put(&budget, edited.clone()),
        )
        .await;
    link_of(&sent);
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    assert_eq!(desk.proposal(&draft).await["document"]["total"], "45.00");

    // A edição primeiro: o envio não manda o que ninguém conferiu.
    let budget = desk.offer("Reforma").await;
    let draft = desk.ready(&budget).await;
    let edited = with(edited, "customer_id", budget["customer"]["id"].clone());
    let (saved, sent) = desk
        .in_order(&budget, desk.put(&budget, edited), desk.send(&draft))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{:?}", saved.body);
    assert_eq!(sent.problem(), (409, "stale"));
    assert_eq!(desk.proposal(&draft).await["state"], "draft");
}

#[tokio::test]
async fn orcamento_arquivado_nao_envia() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let draft = desk.ready(&budget).await;
    desk.act(&budget, "archive").await;
    let draft = desk.proposal(&draft).await;
    let reply = desk.send(&draft).await;
    assert_eq!(reply.problem(), (409, "budget-archived"));
}

/// Mudar os dados da empresa vale para o rascunho, e não para o que já foi enviado.
#[tokio::test]
async fn mudar_o_perfil_nao_mexe_em_proposta_enviada() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, _) = desk.sent(&budget).await;
    let draft = desk.draft(&budget).await;
    desk.put_profile(with(blank(), "document", CNPJ)).await;
    assert_eq!(desk.proposal(&sent).await, sent);
    let company = &desk.proposal(&draft).await["document"]["company"];
    assert_eq!(company["document"], "CNPJ 12.ABC.345/01DE-35");
}
