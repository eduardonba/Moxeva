//! Rascunhos, lista e leitura de propostas.
use api::shared::token::Token;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use uuid::Uuid;

use crate::{
    budgets::{Desk, UNKNOWN, content, hold, id, three_items},
    common::{
        app::{Reply, TestApp},
        unaudited_pool,
    },
    customers::{CNPJ, CPF, customer, with},
    tenant_profile::blank,
};

/// Situações em que `plant` sabe deixar uma proposta. `late` está gravada como enviada, mas venceu.
pub const STATES: [&str; 8] = [
    "draft", "sent", "viewed", "late", "approved", "rejected", "expired", "canceled",
];

/// Situação que a API mostra para cada uma.
pub fn shown(state: &str) -> &str {
    if state == "late" { "expired" } else { state }
}

/// Só o primeiro dos três itens dos exemplos: 45,00.
fn one_item() -> Value {
    json!([three_items()[0]])
}

/// O que se edita numa proposta lida da API, pronto para mandar de volta.
pub fn texts(proposal: &Value) -> Value {
    json!({
        "title": proposal["title"], "intro": proposal["intro"], "terms": proposal["terms"],
        "valid_until": proposal["valid_until"],
    })
}

/// `2027-01-31`, tantos dias depois de hoje em São Paulo.
pub async fn day(desk: &Desk, days: i32) -> String {
    sqlx::query_scalar("SELECT (app_today() + $1)::text")
        .bind(days)
        .fetch_one(&desk.app.db.app)
        .await
        .unwrap()
}

fn one(proposal: &Value) -> String {
    format!("/proposals/{}", id(proposal))
}

impl Desk {
    /// Orçamento de 45,00.
    pub async fn offer(&self, title: &str) -> Value {
        let budget = self.budget(title).await;
        let data = with(content(&budget), "items", one_item());
        self.save(&budget, data).await
    }

    pub async fn ask_draft(&self, budget: &Value) -> Reply {
        let rest = format!("/budgets/{}/proposals", id(budget));
        self.call(Method::POST, &rest, None).await
    }

    pub async fn draft(&self, budget: &Value) -> Value {
        let reply = self.ask_draft(budget).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
        reply.body
    }

    pub async fn proposal(&self, proposal: &Value) -> Value {
        let reply = self.get(&one(proposal)).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        reply.body
    }

    /// Salva os textos na revisão que veio com esta proposta.
    pub async fn put_proposal(&self, proposal: &Value, texts: Value) -> Reply {
        let body = json!({ "revision": proposal["revision"], "proposal": texts });
        self.call(Method::PUT, &one(proposal), Some(body)).await
    }

    /// Proposta nesta situação direto no banco, com o link dela. O documento é o de um envio
    /// verdadeiro, feito com o orçamento como está.
    pub async fn plant(&self, budget: &Value, version: i16, state: &str) -> (Value, Token) {
        let (proposal, token) = (Uuid::now_v7(), Token::generate().unwrap());
        let mut items = budget["items"].clone();
        let mut catalog = Vec::new();
        for item in items.as_array_mut().unwrap() {
            catalog.push(item.as_object_mut().unwrap().remove("catalog_item_id"));
        }
        let past = matches!(state, "late" | "expired");
        let valid_until = day(self, if past { -1 } else { 10 }).await;
        let document = json!({
            "format": 1, "number": budget["number"], "version": version,
            "title": format!("Versão {version}"), "intro": null, "terms": "Condições próprias",
            "sent_on": "2026-01-01", "valid_until": valid_until,
            "company": {
                "name": "Empresa de teste", "legal_name": null, "document": null, "email": null,
                "phone": null, "address": [],
            },
            "customer": { "name": budget["customer"]["name"], "document": null },
            "items": items, "subtotal": budget["subtotal"], "discount": budget["discount"],
            "discount_total": budget["discount_total"], "total": budget["total"],
            "source": {
                "title": budget["title"], "notes": budget["notes"],
                "valid_until": budget["valid_until"], "catalog_item_ids": catalog,
            },
        });
        let status = match state {
            "late" | "viewed" => "sent",
            other => other,
        };
        let was_sent = state != "draft";
        let linked = was_sent && state != "canceled";
        let sql = "INSERT INTO proposals
               (id, tenant_id, budget_id, version, status, title, terms, valid_until, document,
                total, link_id, link_hash, sent_at, sent_by, created_by, closed_at,
                first_viewed_at, last_viewed_at)
             VALUES ($1, $2, $3::uuid, $4, $5, $6, 'Condições próprias', $7::date,
                     CASE WHEN $8 THEN $9::jsonb END, CASE WHEN $8 THEN $10::numeric END,
                     CASE WHEN $11 THEN gen_random_uuid() END, CASE WHEN $11 THEN $12::bytea END,
                     CASE WHEN $8 THEN now() END, CASE WHEN $8 THEN $13 END, $13,
                     CASE WHEN $5 = 'expired' THEN app_day_end($7::date)
                          WHEN $5 NOT IN ('draft', 'sent') THEN now() END,
                     CASE WHEN $14 THEN now() END, CASE WHEN $14 THEN now() END)";
        let mut tx = self.app.db.as_owner(&self.tenant).await;
        sqlx::query(sql)
            .bind(proposal)
            .bind(self.tenant.id)
            .bind(id(budget))
            .bind(version)
            .bind(status)
            .bind(format!("Versão {version}"))
            .bind(valid_until)
            .bind(was_sent)
            .bind(document.to_string())
            .bind(budget["total"].as_str().unwrap())
            .bind(linked)
            .bind(token.hash().to_vec())
            .bind(self.ana.user)
            .bind(state == "viewed")
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        (json!({ "id": proposal, "revision": 1 }), token)
    }

    /// Tudo o que o banco guarda das propostas e dos eventos da empresa.
    pub async fn stored(&self) -> Vec<String> {
        let mut tx = self.app.db.context(Some(self.tenant.id), None).await;
        let mut rows = Vec::new();
        for table in ["proposals", "proposal_events"] {
            let sql = format!("SELECT to_jsonb(t)::text FROM {table} t ORDER BY id");
            let found: Vec<String> = sqlx::query_scalar(AssertSqlSafe(sql))
                .fetch_all(&mut *tx)
                .await
                .unwrap();
            rows.extend(found);
        }
        rows
    }

    /// O que foi auditado sobre propostas: ação e mudanças.
    pub async fn proposal_events(&self) -> Vec<(String, Value)> {
        let events = self.app.db.events(self.tenant.id).await;
        events
            .into_iter()
            .filter(|(action, ..)| action.starts_with("proposal."))
            .map(|(action, _, changes)| (action, changes))
            .collect()
    }
}

#[tokio::test]
async fn cria_rascunho_do_orcamento() {
    let desk = Desk::new().await;
    let terms = with(blank(), "proposal_terms", "Pagamento em 2 vezes.");
    desk.put_profile(with(terms, "document", CNPJ)).await;
    let budget = desk.offer("Reforma da loja").await;
    let valid_until = day(&desk, 30).await;
    let data = with(content(&budget), "valid_until", valid_until.clone());
    let budget = desk.save(&budget, data).await;

    let created = desk.draft(&budget).await;
    let document = json!({
        "format": 1, "number": 1, "version": 1, "title": "Reforma da loja", "intro": null,
        "terms": "Pagamento em 2 vezes.", "sent_on": null, "valid_until": valid_until,
        "company": {
            "name": "Empresa de teste", "legal_name": null,
            "document": "CNPJ 12.ABC.345/01DE-35", "email": null, "phone": null,
            "address": [],
        },
        "customer": { "name": "Cliente", "document": null },
        "items": [{
            "name": "Instalação", "description": "Com material\nincluso", "unit": "hora",
            "quantity": "1.5", "unit_price": "33.33",
            "discount": { "kind": "percent", "value": "10.00" }, "total": "45.00",
        }],
        "subtotal": "45.00", "discount": null, "discount_total": "0.00", "total": "45.00",
    });
    let expected = json!({
        "budget_id": budget["id"], "number": 1, "version": 1, "state": "draft",
        "customer": budget["customer"], "title": "Reforma da loja", "intro": null,
        "terms": "Pagamento em 2 vezes.", "valid_until": valid_until, "revision": 1,
        "budget_revision": 3, "budget_archived": false, "live": null, "sent_at": null,
        "first_viewed_at": null, "last_viewed_at": null, "closed_at": null, "answer": null,
        "events": [],
        "document": document,
    });
    for (field, value) in expected.as_object().unwrap() {
        assert_eq!(&created[field], value, "{field}");
    }
    let reply = desk.get(&one(&created)).await;
    assert_eq!(reply.body, created);
    for hidden in [desk.tenant.id, desk.ana.user] {
        assert!(!reply.text.contains(&hidden.to_string()));
    }
    let changes = json!({ "number": 1, "version": 1 });
    assert_eq!(
        desk.proposal_events().await,
        [("proposal.created".to_owned(), changes)]
    );
    let audited = desk.app.db.audited(desk.tenant.id).await;
    let entity = ("proposal".to_owned(), id(&created).to_owned());
    assert_eq!(audited.last(), Some(&entity));
}

#[tokio::test]
async fn validade_sugerida() {
    let desk = Desk::new().await;
    for (days, copied) in [
        (Some(0), true),
        (Some(30), true),
        (Some(-1), false),
        (None, false),
    ] {
        let budget = desk.budget("Título").await;
        let valid_until = match days {
            Some(days) => json!(day(&desk, days).await),
            None => Value::Null,
        };
        let data = with(content(&budget), "valid_until", valid_until.clone());
        let budget = desk.save(&budget, data).await;
        let expected = if copied { valid_until } else { Value::Null };
        let created = desk.draft(&budget).await;
        assert_eq!(created["valid_until"], expected, "{days:?}");
    }
}

#[tokio::test]
async fn corrigir_o_orcamento_corrige_o_rascunho() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let created = desk.draft(&budget).await;
    assert_eq!(created["document"]["total"], "45.00");
    let data = with(content(&budget), "items", three_items());
    let discount = json!({ "kind": "percent", "value": "7.5" });
    let budget = desk.save(&budget, with(data, "discount", discount)).await;

    let read = desk.proposal(&created).await;
    assert_eq!(read["document"]["total"], "74.03");
    assert_eq!(read["document"]["items"].as_array().unwrap().len(), 3);
    assert_eq!(read["budget_revision"], budget["revision"]);
    assert_eq!(read["revision"], created["revision"]);
}

#[tokio::test]
async fn versao_seguinte_parte_da_anterior() {
    let desk = Desk::new().await;
    desk.put_profile(with(blank(), "proposal_terms", "Padrão da empresa"))
        .await;
    let budget = desk.offer("Reforma").await;
    desk.plant(&budget, 1, "rejected").await;
    let created = desk.draft(&budget).await;
    assert_eq!(created["version"], 2);
    assert_eq!(created["title"], "Versão 1");
    assert_eq!(created["terms"], "Condições próprias");
    // A validade não vem da anterior: é a do orçamento, que não tem.
    assert_eq!(created["valid_until"], Value::Null);

    // Ninguém de fora viu o rascunho: excluído, o número dele volta.
    assert_eq!(desk.delete(&one(&created)).await.status, 204);
    assert_eq!(desk.draft(&budget).await["version"], 2);
}

#[tokio::test]
async fn um_rascunho_por_orcamento() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let first = desk.draft(&budget).await;
    let reply = desk.ask_draft(&budget).await;
    assert_eq!(reply.problem(), (409, "draft-exists"));
    assert_eq!(reply.body["existing"]["id"], first["id"]);

    let budget = desk.offer("Outro").await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    let lock = "SELECT 1 FROM budgets WHERE id = $1 FOR UPDATE";
    hold(&mut gate, lock, &budget).await;
    let release = async {
        desk.app.db.wait_blocked(&mut gate, 2).await;
        gate.commit().await.unwrap();
    };
    let (one, two, ()) = tokio::join!(desk.ask_draft(&budget), desk.ask_draft(&budget), release);
    let (created, refused) = if one.status == 201 {
        (one, two)
    } else {
        (two, one)
    };
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(refused.problem(), (409, "draft-exists"));
    assert_eq!(refused.body["existing"]["id"], created.body["id"]);
}

#[tokio::test]
async fn sem_rascunho_depois_de_aprovada() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let forgotten = desk.draft(&budget).await;
    assert_eq!(desk.read(&budget).await["proposals"][0]["total"], "45.00");
    let (kept, _) = desk.plant(&budget, 2, "approved").await;
    // O orçamento de agora pode ser outro: ao lado do aprovado, o total dele enganaria.
    let page = desk.read(&budget).await;
    let list = desk.get("/proposals").await.body;
    for rows in [&page["proposals"], &list["items"]] {
        let total = |of: &Value| {
            let row = rows
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == of["id"]);
            row.unwrap()["total"].clone()
        };
        assert_eq!(total(&forgotten), Value::Null);
        assert_ne!(total(&kept), Value::Null);
    }
    let approved = (409, "already-approved");
    assert_eq!(desk.ask_draft(&budget).await.problem(), approved);
    let edited = with(texts(&forgotten), "title", "Outro");
    let reply = desk.put_proposal(&forgotten, edited).await;
    assert_eq!(reply.problem(), approved);
    assert_eq!(desk.proposal(&forgotten).await["title"], "Reforma");
    assert_eq!(desk.delete(&one(&forgotten)).await.status, 204);
    assert_eq!(desk.ask_draft(&budget).await.problem(), approved);
}

#[tokio::test]
async fn limite_de_versoes() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    for version in 1..=19 {
        desk.plant(&budget, version, "canceled").await;
    }
    let last = desk.draft(&budget).await;
    assert_eq!(last["version"], 20);
    desk.delete(&one(&last)).await;
    desk.plant(&budget, 20, "canceled").await;
    let reply = desk.ask_draft(&budget).await;
    assert_eq!(reply.problem(), (409, "proposal-limit"));
}

#[tokio::test]
async fn orcamento_arquivado_nao_tem_proposta_nova() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    assert_eq!(desk.act(&budget, "archive").await.status, 204);
    let reply = desk.ask_draft(&budget).await;
    assert_eq!(reply.problem(), (409, "budget-archived"));
}

#[tokio::test]
async fn editar_e_revisao() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let created = desk.draft(&budget).await;
    let valid_until = day(&desk, 5).await;
    let sent = json!({
        "title": "  Reforma   completa ", "intro": "Olá!\r\nSegue a proposta.",
        "terms": "50% no começo", "valid_until": valid_until,
    });
    let reply = desk.put_proposal(&created, sent.clone()).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let saved = reply.body;
    assert_eq!(saved["title"], "Reforma completa");
    assert_eq!(saved["intro"], "Olá!\nSegue a proposta.");
    assert_eq!(saved["document"]["terms"], "50% no começo");
    assert_eq!(saved["document"]["valid_until"], json!(valid_until));
    assert_eq!(saved["revision"], 2);

    let other = desk.put_proposal(&created, with(sent.clone(), "title", "Outra"));
    assert_eq!(other.await.problem(), (409, "stale"));
    let same = desk.put_proposal(&saved, sent).await;
    assert_eq!(same.body, saved);
    let fields = json!({ "fields": ["title", "intro", "terms", "valid_until"] });
    assert_eq!(
        desk.proposal_events().await[1..],
        [("proposal.updated".to_owned(), fields)]
    );

    for (field, value, code) in [
        ("title", " ".to_owned(), "required"),
        ("title", "é".repeat(121), "too_long"),
        ("intro", "é".repeat(5_001), "too_long"),
        ("terms", "é".repeat(10_001), "too_long"),
    ] {
        let reply = desk.put_proposal(&saved, with(texts(&saved), field, value));
        assert_eq!(reply.await.field_errors()[field], code, "{field}");
    }
}

#[tokio::test]
async fn rascunho_incompleto_pode_ser_salvo() {
    let desk = Desk::new().await;
    let budget = desk.budget("Sem itens").await;
    let mut draft = desk.draft(&budget).await;
    for valid_until in [json!("2020-01-01"), Value::Null] {
        let data = with(texts(&draft), "valid_until", valid_until.clone());
        let reply = desk.put_proposal(&draft, data).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        draft = reply.body;
        assert_eq!(draft["valid_until"], valid_until);
    }
    let data = with(texts(&draft), "valid_until", "2027-02-29");
    let reply = desk.put_proposal(&draft, data).await;
    assert_eq!(reply.field_errors()["valid_until"], "invalid_date");
}

#[tokio::test]
async fn so_rascunho_se_exclui() {
    let desk = Desk::new().await;
    for state in STATES {
        let budget = desk.offer("Reforma").await;
        let (planted, _) = desk.plant(&budget, 1, state).await;
        let reply = desk.delete(&one(&planted)).await;
        if state == "draft" {
            assert_eq!(reply.status, StatusCode::NO_CONTENT);
            assert_eq!(desk.get(&one(&planted)).await.status, 404);
            continue;
        }
        assert_eq!(reply.problem(), (409, "not-draft"), "{state}");
        let edited = json!({ "title": "X", "intro": null, "terms": null, "valid_until": null });
        let reply = desk.put_proposal(&planted, edited).await;
        assert_eq!(reply.problem(), (409, "not-draft"), "{state}");
        assert_eq!(desk.proposal(&planted).await["state"], shown(state));
    }
    let deleted = json!({ "number": 1, "version": 1 });
    assert_eq!(
        desk.proposal_events().await,
        [("proposal.deleted".to_owned(), deleted)]
    );
}

#[tokio::test]
async fn documento_mostra_so_o_necessario() {
    let desk = Desk::new().await;
    let ana = json!({
        "kind": "person", "name": "Ana Lima", "document": CPF, "email": "ana@cliente.example",
        "phone": "(11) 91234-5678",
        "address": {
            "postal_code": "04567000", "street": "Rua Secreta", "number": "7", "complement": null,
            "district": null, "city": "Santos", "state": "SP",
        },
        "notes": "Anotação interna",
    });
    let ana = desk.add("/customers", ana).await;
    let budget = json!({ "customer_id": ana["id"], "title": "Óculos" });
    let budget = desk.add("/budgets", budget).await;
    let data = with(content(&budget), "notes", "Observação interna");
    let budget = desk.save(&budget, data).await;
    let created = desk.draft(&budget).await;
    let expected = json!({ "name": "Ana Lima", "document": "CPF ***.982.247-**" });
    assert_eq!(created["document"]["customer"], expected);
    let text = created.to_string();
    for hidden in [
        CPF,
        "529.982",
        "ana@cliente.example",
        "91234",
        "Rua Secreta",
        "Santos",
        "Anotação interna",
        "Observação interna",
    ] {
        assert!(!text.contains(hidden), "{hidden}");
    }

    let company = with(with(customer("Ótica"), "kind", "company"), "document", CNPJ);
    let company = desk.add("/customers", company).await;
    let budget = json!({ "customer_id": company["id"], "title": "Óculos" });
    let budget = desk.add("/budgets", budget).await;
    let created = desk.draft(&budget).await;
    assert_eq!(
        created["document"]["customer"]["document"],
        "CNPJ 12.ABC.345/01DE-35"
    );
}

/// Enviada, quem lê vê o documento gravado, e não o orçamento de agora.
#[tokio::test]
async fn enviada_mostra_o_documento_gravado() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (planted, _) = desk.plant(&budget, 1, "viewed").await;
    let data = with(content(&budget), "items", three_items());
    let budget = desk.save(&budget, data).await;
    let draft = desk.draft(&budget).await;
    assert_eq!(draft["live"], json!({ "version": 1, "state": "viewed" }));

    let read = desk.proposal(&planted).await;
    assert_eq!(read["state"], "viewed");
    assert_eq!(read["document"]["total"], "45.00");
    assert_eq!(read["document"]["sent_on"], "2026-01-01");
    assert!(read["document"].get("source").is_none());
    assert_eq!(read["live"], Value::Null, "a própria não conta");
    assert!(read["first_viewed_at"].is_string());
}

/// Uma vencida diz quando venceu, mesmo que nada tenha sido gravado na hora.
#[tokio::test]
async fn vencida_tem_data_e_evento() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (planted, _) = desk.plant(&budget, 1, "late").await;
    let read = desk.proposal(&planted).await;
    assert_eq!(read["state"], "expired");
    let end: String = sqlx::query_scalar(
        "SELECT to_char(app_day_end(app_today() - 1) AT TIME ZONE 'UTC',
                        'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"')",
    )
    .fetch_one(&desk.app.db.app)
    .await
    .unwrap();
    assert_eq!(read["closed_at"], json!(end));
    let expired = json!({ "type": "expired", "by": null, "at": end });
    assert_eq!(read["events"], json!([expired]));
    // Vencida não é concorrente de ninguém.
    assert_eq!(desk.draft(&budget).await["live"], Value::Null);
}

#[tokio::test]
async fn lista_busca_e_situacao() {
    let desk = Desk::new().await;
    let joao = desk
        .add(
            "/customers",
            with(customer("João D'Ávila"), "document", CPF),
        )
        .await;
    let mut planted = Vec::new();
    for state in STATES {
        let budget = desk.offer(&format!("Título {state}")).await;
        let (proposal, _) = desk.plant(&budget, 1, state).await;
        planted.push((state, id(&proposal).to_owned()));
    }
    let list = |query: String| {
        let desk = &desk;
        async move {
            let reply = desk.get(&format!("/proposals{query}")).await;
            assert_eq!(reply.status, StatusCode::OK, "{query}: {:?}", reply.body);
            let items = reply.body["items"].as_array().unwrap().clone();
            assert_eq!(reply.body["total"], items.len(), "{query}");
            items
        }
    };
    let ids =
        |items: &[Value]| -> Vec<String> { items.iter().map(|item| id(item).to_owned()).collect() };
    let expected = |wanted: &[&str]| -> Vec<String> {
        planted
            .iter()
            .rev()
            .filter(|(state, _)| wanted.contains(state))
            .map(|(_, id)| id.clone())
            .collect()
    };
    assert_eq!(ids(&list(String::new()).await), expected(&STATES));
    for (filter, wanted) in [
        ("draft", &["draft"][..]),
        ("sent", &["sent"]),
        ("viewed", &["viewed"]),
        ("approved", &["approved"]),
        ("rejected", &["rejected"]),
        ("expired", &["late", "expired"]),
        ("canceled", &["canceled"]),
        ("open", &["sent", "viewed"]),
    ] {
        let found = list(format!("?state={filter}")).await;
        assert_eq!(ids(&found), expected(wanted), "{filter}");
        assert!(
            filter == "open" || found.iter().all(|item| item["state"] == filter),
            "{filter}"
        );
    }
    let reply = desk.get("/proposals?state=x").await;
    assert_eq!(reply.problem(), (422, "validation"));

    let budget = json!({ "customer_id": joao["id"], "title": "Óculos 12" });
    let budget = desk.add("/budgets", budget).await;
    desk.draft(&budget).await;
    desk.act(&budget, "archive").await;
    for (query, total) in [
        ("q=9", 1),
        ("q=%239", 1),
        ("q=n%C2%BA%209", 1),
        ("q=oculos", 1),
        ("q=joao", 1),
        ("q=529.982", 1),
        ("q=titulo", 8),
        ("q=joao&state=draft", 1),
        ("q=joao&state=open", 0),
        ("q=inexistente", 0),
    ] {
        assert_eq!(list(format!("?{query}")).await.len(), total, "{query}");
    }
    let found = list("?q=joao".into()).await.remove(0);
    let fields = json!({
        "budget_id": budget["id"], "number": 9, "version": 1, "title": "Óculos 12",
        "state": "draft", "total": "0.00", "valid_until": null, "sent_at": null,
        "budget_archived": true, "customer": budget["customer"],
    });
    for (field, value) in fields.as_object().unwrap() {
        assert_eq!(&found[field], value, "{field}");
    }
}

/// Quem procura `12` vê primeiro as do orçamento 12, e não as mais novas que têm 12 no meio.
#[tokio::test]
async fn numero_exato_vem_primeiro() {
    let desk = Desk::new().await;
    let first = desk.offer("Um").await;
    let second = desk.offer("Sala 1").await;
    for budget in [&first, &second] {
        desk.draft(budget).await;
    }
    let reply = desk.get("/proposals?q=1").await;
    let numbers: Vec<_> = reply.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["number"].clone())
        .collect();
    assert_eq!(numbers, [1, 2]);
}

/// Num rascunho, o total da lista é o do orçamento agora. Numa enviada, o que foi enviado.
#[tokio::test]
async fn total_da_lista() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    desk.plant(&budget, 1, "sent").await;
    desk.draft(&budget).await;
    let data = with(content(&budget), "items", three_items());
    desk.save(&budget, data).await;
    let reply = desk.get("/proposals").await;
    let items = reply.body["items"].as_array().unwrap();
    assert_eq!(items[0]["state"], "draft");
    assert_eq!(items[0]["total"], "80.03");
    assert_eq!(items[1]["state"], "sent");
    assert_eq!(items[1]["total"], "45.00");
}

/// Todas as rotas de uma proposta.
fn calls(proposal: &Value) -> Vec<(Method, String, Option<Value>)> {
    let update = json!({
        "revision": 1,
        "proposal": { "title": "Invadida", "intro": null, "terms": null, "valid_until": null },
    });
    vec![
        (Method::GET, one(proposal), None),
        (Method::PUT, one(proposal), Some(update)),
        (Method::DELETE, one(proposal), None),
    ]
}

#[tokio::test]
async fn proposta_de_outra_empresa_nao_existe() {
    let (desk, other) = (Desk::new().await, Desk::new().await);
    let budget = desk.offer("Reforma").await;
    let draft = desk.draft(&budget).await;
    let before = desk.stored().await;
    let mut calls = calls(&draft);
    let rest = format!("/budgets/{}/proposals", id(&budget));
    calls.push((Method::POST, rest, None));
    for (method, rest, body) in calls {
        let theirs = other.call(method.clone(), &rest, body.clone()).await;
        assert_eq!(theirs.problem(), (404, "not-found"), "{method} {rest}");
        let mine = [id(&draft), id(&budget)];
        let invented = mine.iter().fold(rest, |rest, id| rest.replace(id, UNKNOWN));
        let invented = other.call(method, &invented, body).await;
        assert_eq!(theirs.fingerprint(), invented.fingerprint());
    }
    assert_eq!(desk.stored().await, before);
    let reply = other.get("/proposals").await;
    assert_eq!(reply.body["total"], 0);
}

/// Nada que leve ao cliente: nem o endereço, nem o token, nem algo com o tamanho de um.
pub fn assert_no_link(reply: &Reply) {
    for word in ["\"url\"", "\"link\"", "token", "link_id", "/p/"] {
        assert!(!reply.text.contains(word), "{word}: {}", reply.text);
    }
    let longest = reply
        .text
        .split(|c: char| !c.is_ascii_hexdigit())
        .map(str::len)
        .max();
    assert!(longest < Some(64), "{}", reply.text);
}

#[tokio::test]
async fn leitura_ve_sem_link() {
    let desk = Desk::new().await;
    let reader = desk.app.joins(&desk.tenant, "viewer").await;
    let budget = desk.offer("Reforma").await;
    let (sent, _) = desk.plant(&budget, 1, "sent").await;
    let draft = desk.draft(&budget).await;
    for rest in ["/proposals".to_owned(), one(&sent), one(&draft)] {
        let reply = desk
            .call_as(&reader.session, Method::GET, &rest, None)
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{rest}");
        assert_no_link(&reply);
    }
    for (method, rest, body) in calls(&draft).into_iter().skip(1) {
        let reply = desk.call_as(&reader.session, method, &rest, body).await;
        assert_eq!(reply.problem(), (403, "forbidden"), "{rest}");
    }
}

#[tokio::test]
async fn proposta_e_auditoria_andam_juntas() {
    let desk = Desk::new().await;
    desk.app.db.break_audit().await;
    let broken = TestApp::with(|state| state.db = unaudited_pool()).await;
    let budget = desk.offer("Reforma").await;
    let draft = desk.draft(&budget).await;
    let empty = desk.offer("Sem proposta").await;
    let before = desk.stored().await;
    let mut calls = calls(&draft).split_off(1);
    let rest = format!("/budgets/{}/proposals", id(&empty));
    calls.push((Method::POST, rest, None));
    for (method, rest, body) in calls {
        let path = format!("/v1/t/{}{rest}", desk.tenant.slug);
        let reply = broken
            .call(method, &path, body)
            .session(&desk.ana.session)
            .await;
        assert_eq!(reply.problem(), (500, "internal-error"), "{rest}");
    }
    assert_eq!(desk.stored().await, before);
}
