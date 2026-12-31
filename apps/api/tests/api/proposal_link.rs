//! A proposta como o cliente a vê: sem conta, só com o link.
use std::time::Duration;

use api::shared::{pdf::PdfQueue, token::Token};
use axum::http::{Method, StatusCode, header};
use serde_json::{Value, json};

use crate::{
    budgets::{Desk, content, hold, id},
    common::{
        app::{Call, TestApp},
        app_pool,
    },
    customers::{CPF, with},
    pdf::{attachment, file, of_proposal},
    proposal_changes::link_of,
    proposals::{STATES, texts},
    tenant_logo::{BLUE, RED, color_of},
};

const PATH: &str = "/v1/public/proposals";
const GONE: (u16, &str) = (404, "invalid-link");

pub fn on(desk: &Desk, action: &str, body: Value) -> Call {
    desk.app.post(&format!("{PATH}/{action}"), body)
}

pub fn open(desk: &Desk, token: &Token) -> Call {
    on(desk, "open", json!({ "token": token.expose() }))
}

pub fn viewed(desk: &Desk, token: &Token) -> Call {
    on(desk, "viewed", json!({ "token": token.expose() }))
}

pub fn pdf(desk: &Desk, token: &Token) -> Call {
    on(desk, "pdf", json!({ "token": token.expose() }))
}

pub fn logo(desk: &Desk, token: &Token) -> Call {
    on(desk, "logo", json!({ "token": token.expose() }))
}

pub fn signed(token: &Token, decision: &str, name: &str, note: Option<&str>) -> Value {
    json!({ "token": token.expose(), "decision": decision, "name": name, "note": note })
}

pub fn approve(desk: &Desk, token: &Token) -> Call {
    on(desk, "answer", signed(token, "approved", "Maria", None))
}

/// Prende a linha de uma proposta.
const ROW: &str = "SELECT 1 FROM proposals WHERE id = $1 FOR UPDATE";

/// Os tipos dos eventos de uma proposta, do mais novo para o mais antigo.
fn kinds(proposal: &Value) -> Vec<&Value> {
    let events = proposal["events"].as_array().unwrap();
    events.iter().map(|event| &event["type"]).collect()
}

#[tokio::test]
async fn cliente_abre_a_proposta() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, token) = desk.sent(&budget).await;
    let expected = json!({
        "state": "sent", "company": "Empresa de teste", "number": 1,
        "valid_until": sent["valid_until"], "document": sent["document"], "answer": null,
        "viewing_as_member": false, "logo": false,
    });
    let reply = open(&desk, &token).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body, expected);
    assert_eq!(viewed(&desk, &token).await.status, 204);
    // O cliente não precisa saber que é observado.
    assert_eq!(open(&desk, &token).await.body, expected);
}

#[tokio::test]
async fn todo_link_que_nao_vale_responde_igual() {
    let desk = Desk::new().await;
    desk.paint_logo(BLUE).await;
    let budget = desk.offer("Trocado").await;
    let (replaced, old) = desk.sent(&budget).await;
    desk.on(&replaced, "link", None).await;
    let budget = desk.offer("Cancelado").await;
    let (sent, canceled) = desk.sent(&budget).await;
    desk.on(&sent, "cancel", None).await;
    let budget = desk.offer("Substituído").await;
    let (_, superseded) = desk.sent(&budget).await;
    let (_, valid) = desk.sent(&budget).await;
    let invite = desk
        .app
        .db
        .invite(&desk.tenant, desk.ana.user, "x@teste.example", "viewer");
    let (_, invitation) = invite.await;
    let mut dead: Vec<String> = [&old, &canceled, &superseded, &invitation]
        .map(|token| token.expose().to_owned())
        .into();
    dead.push(Token::generate().unwrap().expose().to_owned());
    dead.push(String::new());
    dead.push(valid.expose()[..63].to_owned());
    dead.push(valid.expose().to_uppercase());
    for action in ["open", "viewed", "answer", "pdf", "logo"] {
        let mut seen = None;
        for token in &dead {
            let mut body = json!({ "token": token });
            if action == "answer" {
                body = json!({
                    "token": token, "decision": "approved", "name": "Maria", "note": null,
                });
            }
            let reply = on(&desk, action, body).await;
            assert_eq!(reply.problem(), GONE, "{action} {token}");
            let print = reply.fingerprint();
            assert_eq!(seen.get_or_insert_with(|| print.clone()), &print);
        }
    }
    assert_eq!(open(&desk, &valid).await.status, StatusCode::OK);
}

#[tokio::test]
async fn vencida_nao_entrega_nada() {
    let desk = Desk::new().await;
    desk.paint_logo(BLUE).await;
    let invented = Token::generate().unwrap();
    for state in ["late", "expired"] {
        let budget = desk.offer("Título secreto").await;
        let (planted, token) = desk.plant(&budget, 1, state).await;
        let reply = open(&desk, &token).await;
        let expected = json!({
            "state": "expired", "company": "Empresa de teste", "number": budget["number"],
            "valid_until": desk.proposal(&planted).await["valid_until"], "document": null,
            "answer": null, "viewing_as_member": false, "logo": false,
        });
        assert_eq!(reply.body, expected, "{state}");
        for ask in [pdf, logo] {
            let reply = ask(&desk, &token).await;
            assert_eq!(reply.problem(), GONE, "{state}");
            let unknown = ask(&desk, &invented).await;
            assert_eq!(reply.fingerprint(), unknown.fingerprint());
        }
        for hidden in [
            "45.00",
            "Versão",
            "secreto",
            "Instalação",
            "Cliente",
            "version",
        ] {
            assert!(!reply.text.contains(hidden), "{hidden}");
        }
        let viewed = viewed(&desk, &token).await;
        assert_eq!(viewed.status, StatusCode::NO_CONTENT);
    }
}

#[tokio::test]
async fn resposta_publica_nao_vaza() {
    let desk = Desk::new().await;
    let ana = json!({
        "kind": "person", "name": "Ana Lima", "document": CPF, "email": "ana@cliente.example",
        "phone": "(11) 91234-5678",
        "address": {
            "postal_code": "04567000", "street": "Rua Secreta", "number": "7", "complement": null,
            "district": null, "city": "Santos", "state": "SP",
        },
        "notes": "Anotação do cadastro",
    });
    let ana = desk.add("/customers", ana).await;
    let budget = json!({ "customer_id": ana["id"], "title": "Óculos" });
    let budget = desk.add("/budgets", budget).await;
    let data = with(content(&budget), "notes", "Observação interna");
    let items = json!([crate::budgets::three_items()[0]]);
    let budget = desk.save(&budget, with(data, "items", items)).await;
    let (sent, token) = desk.sent(&budget).await;
    let opened = open(&desk, &token).await;
    let body = signed(&token, "rejected", "Ana", Some("Motivo da recusa"));
    let answered = on(&desk, "answer", body).await;
    assert_eq!(answered.status, StatusCode::OK, "{:?}", answered.body);
    let again = open(&desk, &token).await;
    assert_eq!(again.body, answered.body);
    assert_eq!(
        desk.proposal(&sent).await["answer"]["note"],
        "Motivo da recusa"
    );
    let ids = [desk.tenant.id, desk.ana.user].map(|id| id.to_string());
    for reply in [opened, answered, again] {
        assert!(reply.text.contains("***.982.247-**"));
        for hidden in [
            CPF,
            "529",
            "ana@cliente.example",
            "91234",
            "Rua Secreta",
            "Santos",
            "Anotação do cadastro",
            "Observação interna",
            "Motivo da recusa",
            "source",
            "revision",
            "catalog",
            "owner",
            &desk.ana.email,
            id(&sent),
            id(&budget),
            id(&ana),
            &ids[0],
            &ids[1],
        ] {
            assert!(!reply.text.contains(hidden), "{hidden}: {}", reply.text);
        }
    }
}

#[tokio::test]
async fn aprovar_pelo_link() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, token) = desk.sent(&budget).await;
    let audited = desk.app.db.events(desk.tenant.id).await.len();
    let body = signed(&token, "approved", "  Maria   Souza ", None);
    let reply = on(&desk, "answer", body).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let after = desk.proposal(&sent).await;
    let answer = json!({
        "decision": "approved", "by_client": true, "name": "Maria Souza", "at": after["closed_at"],
    });
    assert_eq!(reply.body["state"], "approved");
    assert_eq!(reply.body["answer"], answer);
    assert_eq!(reply.body["document"], sent["document"]);
    assert_eq!(after["state"], "approved");
    assert_eq!(after["answer"], with(answer, "note", Value::Null));
    assert_eq!(kinds(&after), ["approved", "sent"]);
    assert_eq!(after["events"][0]["by"], Value::Null);
    assert_eq!(desk.app.db.events(desk.tenant.id).await.len(), audited);
    let (ip, agent): (i32, String) = sqlx::query_as(
        "SELECT octet_length(ip_hash), user_agent FROM proposal_events
         WHERE proposal_id = $1::uuid AND type = 'approved'",
    )
    .bind(id(&sent))
    .fetch_one(&mut *desk.app.db.as_owner(&desk.tenant).await)
    .await
    .unwrap();
    assert_eq!((ip, agent.as_str()), (32, "Navegador de teste"));
}

#[tokio::test]
async fn recusar_com_motivo() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, token) = desk.sent(&budget).await;
    for (body, field, code) in [
        (
            signed(&token, "approved", "Maria", Some("Obrigada")),
            "note",
            "not_allowed",
        ),
        (signed(&token, "approved", " ", None), "name", "required"),
        (
            signed(&token, "rejected", &"é".repeat(81), None),
            "name",
            "too_long",
        ),
        (
            signed(&token, "rejected", "www.exemplo", None),
            "name",
            "invalid_characters",
        ),
        (
            signed(&token, "rejected", "Maria", Some(&"é".repeat(1_001))),
            "note",
            "too_long",
        ),
    ] {
        let reply = on(&desk, "answer", body).await;
        assert_eq!(reply.field_errors()[field], code, "{field}");
    }
    let unknown = on(&desk, "answer", signed(&token, "canceled", "Maria", None));
    assert_eq!(unknown.await.problem(), (422, "validation"));
    let body = signed(&token, "rejected", "Maria", Some(" Muito\r\ncaro "));
    let reply = on(&desk, "answer", body).await;
    assert_eq!(reply.body["state"], "rejected");
    assert_eq!(reply.body["answer"].get("note"), None);
    let after = desk.proposal(&sent).await;
    assert_eq!(after["answer"]["note"], "Muito\ncaro");
    assert_eq!(after["answer"]["by_client"], true);
}

/// A resposta que a empresa registrou mostra a empresa, e não a pessoa.
#[tokio::test]
async fn resposta_da_empresa_nao_diz_quem() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, token) = desk.sent(&budget).await;
    desk.answers(&sent, "approved", Some("Por telefone")).await;
    let reply = open(&desk, &token).await;
    let answer = json!({
        "decision": "approved", "by_client": false, "name": "Empresa de teste",
        "at": desk.proposal(&sent).await["closed_at"],
    });
    assert_eq!(reply.body["answer"], answer);
    assert!(!reply.text.contains("telefone"));
    let reply = approve(&desk, &token).await;
    assert_eq!(reply.problem(), (409, "already-answered"));
}

#[tokio::test]
async fn aprovar_duas_vezes() {
    let desk = Desk::new().await;
    let budget = desk.offer("Em sequência").await;
    let (_, token) = desk.sent(&budget).await;
    assert_eq!(approve(&desk, &token).await.status, StatusCode::OK);
    let answered = (409, "already-answered");
    assert_eq!(approve(&desk, &token).await.problem(), answered);

    let budget = desk.offer("Ao mesmo tempo").await;
    let (sent, token) = desk.sent(&budget).await;
    let mails = desk.app.mails(&desk.ana.email).await.len();
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    hold(&mut gate, ROW, &sent).await;
    let rita = on(&desk, "answer", signed(&token, "rejected", "Rita", None));
    let (first, second) = desk.queue(gate, approve(&desk, &token), rita).await;
    assert_eq!(first.status, StatusCode::OK, "{:?}", first.body);
    assert_eq!(second.problem(), answered);
    let after = desk.proposal(&sent).await;
    assert_eq!(after["answer"]["name"], "Maria");
    assert_eq!(kinds(&after), ["approved", "sent"]);
    assert_eq!(desk.app.mails(&desk.ana.email).await.len(), mails + 1);
}

#[tokio::test]
async fn aprovar_enquanto_sai_versao_nova() {
    let desk = Desk::new().await;
    // O cliente chega antes: vale a aprovação, e nada é enviado.
    let budget = desk.offer("Reforma").await;
    let (first, token) = desk.sent(&budget).await;
    let draft = desk.ready(&budget).await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    hold(&mut gate, ROW, &first).await;
    let (approved, sent) = desk
        .queue(gate, approve(&desk, &token), desk.send(&draft))
        .await;
    assert_eq!(approved.status, StatusCode::OK, "{:?}", approved.body);
    assert_eq!(sent.problem(), (409, "already-approved"));
    assert_eq!(desk.proposal(&first).await["state"], "approved");
    assert_eq!(desk.proposal(&draft).await["state"], "draft");

    // A empresa chega antes: o link antigo já não existe.
    let budget = desk.offer("Reforma").await;
    let (first, token) = desk.sent(&budget).await;
    let draft = desk.ready(&budget).await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    hold(&mut gate, ROW, &first).await;
    let (sent, approved) = desk
        .queue(gate, desk.send(&draft), approve(&desk, &token))
        .await;
    link_of(&sent);
    assert_eq!(approved.problem(), GONE);
    assert_eq!(desk.proposal(&first).await["state"], "canceled");
    assert_eq!(desk.proposal(&draft).await["state"], "sent");
}

#[tokio::test]
async fn aprovar_enquanto_o_link_e_trocado() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, token) = desk.sent(&budget).await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    hold(&mut gate, ROW, &sent).await;
    let (replaced, approved) = desk
        .queue(gate, desk.on(&sent, "link", None), approve(&desk, &token))
        .await;
    assert_eq!(approved.problem(), GONE);
    assert_eq!(desk.proposal(&sent).await["state"], "sent");
    let reply = approve(&desk, &link_of(&replaced)).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
}

#[tokio::test]
async fn vencida_nao_aceita_resposta() {
    let desk = Desk::new().await;
    for state in ["late", "expired"] {
        let budget = desk.offer("Reforma").await;
        let (_, token) = desk.plant(&budget, 1, state).await;
        let before = desk.stored().await;
        let reply = approve(&desk, &token).await;
        assert_eq!(reply.problem(), (409, "proposal-expired"), "{state}");
        assert_eq!(desk.stored().await, before);
    }
}

#[tokio::test]
async fn ultimo_dia_vale() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let draft = desk.draft(&budget).await;
    let today = crate::proposals::day(&desk, 0).await;
    let data = with(texts(&draft), "valid_until", today);
    let draft = desk.put_proposal(&draft, data).await.body;
    let token = link_of(&desk.send(&draft).await);
    assert_eq!(approve(&desk, &token).await.status, StatusCode::OK);
}

#[tokio::test]
async fn visualizacao() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, token) = desk.sent(&budget).await;
    assert_eq!(viewed(&desk, &token).await.status, 204);
    let first = desk.proposal(&sent).await;
    assert_eq!(first["state"], "viewed");
    assert!(first["first_viewed_at"].is_string());
    assert_eq!(first["first_viewed_at"], first["last_viewed_at"]);
    assert_eq!(first["revision"], sent["revision"]);
    assert_eq!(kinds(&first), ["viewed", "sent"]);
    assert_eq!(first["events"][0]["by"], Value::Null);
    viewed(&desk, &token).await;
    let second = desk.proposal(&sent).await;
    assert_eq!(second["first_viewed_at"], first["first_viewed_at"]);
    assert_ne!(second["last_viewed_at"], first["last_viewed_at"]);
    assert_eq!(second["events"], first["events"]);

    let budget = desk.offer("Duas juntas").await;
    let (sent, token) = desk.sent(&budget).await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    hold(&mut gate, ROW, &sent).await;
    let (one, two) = desk
        .queue(gate, viewed(&desk, &token), viewed(&desk, &token))
        .await;
    assert_eq!((one.status.as_u16(), two.status.as_u16()), (204, 204));
    assert_eq!(kinds(&desk.proposal(&sent).await), ["viewed", "sent"]);
}

#[tokio::test]
async fn abrir_nao_conta_como_visualizacao() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    let before = desk.stored().await;
    for _ in 0..5 {
        assert_eq!(open(&desk, &token).await.status, StatusCode::OK);
    }
    assert_eq!(desk.stored().await, before);
}

#[tokio::test]
async fn membro_ve_como_o_cliente() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    let before = desk.stored().await;
    let client = open(&desk, &token).await.body;
    let mut sessions = vec![desk.ana.session.clone()];
    for role in ["admin", "sales", "viewer"] {
        sessions.push(desk.app.joins(&desk.tenant, role).await.session);
    }
    for session in &sessions {
        let reply = open(&desk, &token).session(session).await;
        assert_eq!(
            reply.body,
            with(client.clone(), "viewing_as_member", json!(true))
        );
        assert_eq!(viewed(&desk, &token).session(session).await.status, 204);
        let reply = approve(&desk, &token).session(session).await;
        assert_eq!(reply.problem(), (403, "member-view"));
    }
    assert_eq!(desk.stored().await, before);

    // Quem é de outra empresa, ou já saiu desta, é um cliente como outro qualquer.
    let (_, stranger) = desk.app.founded().await;
    let gone = desk.app.joins(&desk.tenant, "sales").await;
    let mut tx = desk.app.db.as_owner(&desk.tenant).await;
    sqlx::query("DELETE FROM tenant_memberships WHERE id = $1")
        .bind(gone.member)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let reply = open(&desk, &token).session(&stranger.session).await;
    assert_eq!(reply.body, client);
    let reply = viewed(&desk, &token).session(&gone.session).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    let reply = approve(&desk, &token).session(&gone.session).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
}

#[tokio::test]
async fn cookie_ruim_nao_atrapalha_o_cliente() {
    let desk = Desk::new().await;
    let expired = desk.app.session_for(desk.ana.user).await;
    let hash = Token::parse(&expired).unwrap().hash();
    sqlx::query("UPDATE user_sessions SET idle_expires_at = now() WHERE token_hash = $1")
        .bind(hash.as_slice())
        .execute(&desk.app.db.owner)
        .await
        .unwrap();
    let invented = Token::generate().unwrap();
    for cookie in [expired.as_str(), invented.expose(), "lixo"] {
        let budget = desk.offer("Reforma").await;
        let (_, token) = desk.sent(&budget).await;
        let reply = open(&desk, &token).session(cookie).await;
        assert_eq!(reply.body["viewing_as_member"], false, "{cookie}");
        let reply = approve(&desk, &token).session(cookie).await;
        assert_eq!(reply.status, StatusCode::OK, "{cookie}: {:?}", reply.body);
    }
}

#[tokio::test]
async fn limites() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    let budget = desk.offer("Outra").await;
    let (_, other) = desk.sent(&budget).await;
    // Inventar links não gasta a vez de nenhum deles.
    for _ in 0..15 {
        let invented = Token::generate().unwrap();
        assert_eq!(approve(&desk, &invented).await.problem(), GONE);
    }
    for n in 0..10 {
        let status = if n == 0 { 200 } else { 409 };
        assert_eq!(approve(&desk, &token).await.status, status, "{n}");
    }
    let reply = approve(&desk, &token).await;
    assert_eq!(reply.problem(), (429, "rate-limited"));
    assert!(reply.headers.contains_key("retry-after"));
    assert_eq!(approve(&desk, &other).await.status, StatusCode::OK);

    let from = |n: i32| {
        let call = open(&desk, &other).with_ip("198.51.100.9");
        async move { (n, call.await) }
    };
    for n in 1..=120 {
        assert_eq!(from(n).await.1.status, StatusCode::OK, "{n}");
    }
    assert_eq!(from(121).await.1.problem(), (429, "rate-limited"));
    assert_eq!(open(&desk, &other).await.status, StatusCode::OK);
}

#[tokio::test]
async fn aviso_por_email() {
    let desk = Desk::new().await;
    for (decision, note, subject, result) in [
        (
            "approved",
            None,
            "Sua proposta foi aprovada",
            "A proposta 1 foi aprovada pelo link.",
        ),
        (
            "rejected",
            Some("Veja https://golpe.example"),
            "Sua proposta foi recusada",
            "A proposta 2 foi recusada pelo link.",
        ),
    ] {
        let budget = desk.offer("Reforma").await;
        let (sent, token) = desk.sent(&budget).await;
        let body = signed(&token, decision, "Maria <b>", note);
        assert_eq!(on(&desk, "answer", body).await.status, StatusCode::OK);
        let mail = desk.app.mails(&desk.ana.email).await.pop().unwrap();
        assert_eq!(mail.subject, subject);
        assert!(mail.text.contains(result), "{}", mail.text);
        let link = format!(
            "{}/t/{}/propostas/{}",
            crate::common::app::ORIGIN,
            desk.tenant.slug,
            id(&sent)
        );
        for part in [&mail.text, &mail.html] {
            assert!(part.contains(&link));
            for hidden in ["Maria", "golpe", "Reforma", token.expose()] {
                assert!(!part.contains(hidden), "{hidden}");
            }
        }
    }
    assert_eq!(desk.app.mails(&desk.ana.email).await.len(), 2);

    // Quem enviou saiu da empresa, ou não tem mais conta: ninguém é avisado, e a resposta vale.
    for removal in [
        "DELETE FROM tenant_memberships WHERE user_id = $1",
        "DELETE FROM users WHERE id = $1",
    ] {
        let seller = desk.app.joins(&desk.tenant, "sales").await;
        let budget = desk.offer("Reforma").await;
        let draft = desk.ready(&budget).await;
        let path = format!("/proposals/{}/send", id(&draft));
        let body = json!({
            "revision": draft["revision"], "budget_revision": draft["budget_revision"],
        });
        let reply = desk
            .call_as(&seller.session, Method::POST, &path, Some(body))
            .await;
        let token = link_of(&reply);
        let mut tx = desk.app.db.as_owner(&desk.tenant).await;
        for sql in ["DELETE FROM tenant_memberships WHERE user_id = $1", removal] {
            sqlx::query(sql)
                .bind(seller.user)
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        tx.commit().await.unwrap();
        assert_eq!(approve(&desk, &token).await.status, StatusCode::OK);
        assert!(desk.app.mails(&seller.email).await.is_empty());
        assert_eq!(desk.proposal(&draft).await["state"], "approved");
    }
    assert_eq!(desk.app.mails(&desk.ana.email).await.len(), 2);
}

#[tokio::test]
async fn outra_origem_nao_responde() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    let before = desk.stored().await;
    let reply = approve(&desk, &token)
        .with_origin("https://outro.example")
        .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    assert_eq!(desk.stored().await, before);
}

#[tokio::test]
async fn token_so_onde_deve() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (sent, old) = desk.sent(&budget).await;
    let token = link_of(&desk.on(&sent, "link", None).await);
    viewed(&desk, &token).await;
    assert_eq!(approve(&desk, &token).await.status, StatusCode::OK);
    let mut tx = desk.app.db.as_owner(&desk.tenant).await;
    let hex = |token: &Token| -> String {
        token
            .hash()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    for (table, sql) in [
        (
            "audit_logs",
            "SELECT to_jsonb(t)::text FROM audit_logs t WHERE tenant_id = $1",
        ),
        (
            "proposal_events",
            "SELECT to_jsonb(t)::text FROM proposal_events t WHERE tenant_id = $1",
        ),
        (
            "proposals",
            "SELECT (to_jsonb(t) - 'link_hash')::text FROM proposals t WHERE tenant_id = $1",
        ),
    ] {
        let rows: Vec<String> = sqlx::query_scalar(sql)
            .bind(desk.tenant.id)
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        assert!(!rows.is_empty(), "{table}");
        for row in rows {
            for token in [&old, &token] {
                assert!(!row.contains(token.expose()), "{table}");
                assert!(!row.contains(&hex(token)), "{table}");
            }
        }
    }
}

/// Em toda situação, abrir dá uma resposta que existe, e nunca um erro interno.
#[tokio::test]
async fn toda_situacao_tem_resposta() {
    let desk = Desk::new().await;
    for state in STATES {
        let budget = desk.budget(state).await;
        let (_, token) = desk.plant(&budget, 1, state).await;
        let reply = open(&desk, &token).await;
        let expected = match state {
            "draft" | "canceled" => None,
            "viewed" => Some("sent"),
            "late" => Some("expired"),
            other => Some(other),
        };
        match expected {
            Some(expected) => assert_eq!(reply.body["state"], expected, "{state}"),
            None => assert_eq!(reply.problem(), GONE, "{state}"),
        }
    }
}

/// O mesmo arquivo que a empresa baixa, sem contar como visita nem ficar no histórico.
#[tokio::test]
async fn cliente_baixa_o_pdf() {
    let desk = Desk::new().await;
    desk.paint_logo(BLUE).await;
    let budget = desk.offer("Aberta").await;
    let (sent, waiting) = desk.sent(&budget).await;
    let budget = desk.offer("Do cliente").await;
    let (approved, yes) = desk.sent(&budget).await;
    assert_eq!(approve(&desk, &yes).await.status, StatusCode::OK);
    let budget = desk.offer("Da empresa").await;
    let (rejected, no) = desk.sent(&budget).await;
    desk.answers(&rejected, "rejected", None).await;

    for (number, proposal, token) in [
        (1, &sent, &waiting),
        (2, &approved, &yes),
        (3, &rejected, &no),
    ] {
        let before = desk.stored().await;
        let audited = desk.app.db.events(desk.tenant.id).await.len();
        let reply = pdf(&desk, token).await;
        let (name, bytes) = file(&reply);
        assert_eq!(name, attachment(&format!("proposta-{number}.pdf")));
        assert_eq!(desk.stored().await, before);
        assert_eq!(desk.app.db.events(desk.tenant.id).await.len(), audited);
        let same = desk.get(&of_proposal(proposal)).await;
        assert!(file(&same).1 == bytes, "{number}: a empresa baixa outro");
    }
}

#[tokio::test]
async fn membro_tambem_baixa_pelo_link() {
    let desk = Desk::new().await;
    desk.paint_logo(BLUE).await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    let viewer = desk.app.joins(&desk.tenant, "viewer").await;
    for session in [&desk.ana.session, &viewer.session] {
        file(&pdf(&desk, &token).session(session).await);
        assert_eq!(color_of(&logo(&desk, &token).session(session).await), BLUE);
    }
}

#[tokio::test]
async fn limite_por_endereco() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    for _ in 0..15 {
        let invented = Token::generate().unwrap();
        assert_eq!(pdf(&desk, &invented).await.problem(), GONE);
    }
    for _ in 0..10 {
        file(&pdf(&desk, &token).await);
    }
    let reply = pdf(&desk, &token).await;
    assert_eq!(reply.problem(), (429, "rate-limited"));
    assert!(reply.headers.contains_key(header::RETRY_AFTER));
    file(&pdf(&desk, &token).with_ip("198.51.100.9").await);
}

/// Quem inventa links não entra na fila, e quem espera nela não prende a conexão.
#[tokio::test]
async fn fila_do_pdf_pelo_link() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    let ask = |app: &TestApp, action: &str, token: &Token| {
        app.post(
            &format!("{PATH}/{action}"),
            json!({ "token": token.expose() }),
        )
    };
    let full = TestApp::with(|state| state.pdf = PdfQueue::new(0, Duration::from_millis(10))).await;
    let invented = Token::generate().unwrap();
    assert_eq!(ask(&full, "pdf", &invented).await.problem(), GONE);
    assert_eq!(ask(&full, "pdf", &token).await.problem(), (503, "busy"));

    let app = TestApp::with(|state| {
        state.db = app_pool(1);
        state.pdf = PdfQueue::new(0, Duration::from_secs(120));
    })
    .await;
    let others = async {
        for _ in 0..10 {
            let open = tokio::time::timeout(Duration::from_secs(30), ask(&app, "open", &token));
            let reply = open.await.expect("sem conexão livre");
            assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    };
    tokio::select! {
        reply = async { ask(&app, "pdf", &token).await } => panic!("o PDF não esperou: {}", reply.status),
        () = others => {}
    }
}

#[tokio::test]
async fn logo_nova_vale_para_proposta_antiga() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    // Sem logo, a resposta é a de um link que não vale: a página nem pede a imagem.
    let without = open(&desk, &token).await;
    assert_eq!(without.body["logo"], false);
    assert_eq!(logo(&desk, &token).await.problem(), GONE);
    let stored = desk.stored().await;

    let mut files = vec![pdf(&desk, &token).await.bytes];
    for color in [RED, BLUE] {
        desk.paint_logo(color).await;
        let opened = open(&desk, &token).await;
        assert_eq!(
            opened.body,
            with(without.body.clone(), "logo", json!(true)),
            "o documento não muda"
        );
        assert_eq!(color_of(&logo(&desk, &token).await), color);
        let reply = pdf(&desk, &token).await;
        file(&reply);
        assert!(files.iter().all(|before| *before != reply.bytes));
        files.push(reply.bytes);
    }
    let answered = approve(&desk, &token).await;
    assert_eq!(answered.body["logo"], true, "{:?}", answered.body);
    assert_eq!(color_of(&logo(&desk, &token).await), BLUE);
    desk.drop_logo().await;
    assert_eq!(open(&desk, &token).await.body["logo"], false);
    assert_eq!(logo(&desk, &token).await.problem(), GONE);
    let documents = |rows: &[String]| -> Vec<Value> {
        let rows = rows
            .iter()
            .map(|row| serde_json::from_str::<Value>(row).unwrap());
        rows.filter_map(|row| row.get("document").cloned())
            .collect()
    };
    assert_eq!(documents(&desk.stored().await), documents(&stored));
}
