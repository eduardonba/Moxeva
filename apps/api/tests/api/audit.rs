//! A consulta da auditoria: quem vê, o que aparece e como se anda por ela.
use std::collections::{BTreeMap, BTreeSet};

use api::shared::audit::{Subject, TenantAction};
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    budgets::{Desk, UNKNOWN, content, id, three_items},
    common::{
        TestTenant,
        app::{Person, Reply, TestApp},
        unique_email,
    },
    customers::{CPF, customer, with},
    proposal_changes::link_of,
    proposals::{day, texts},
    tenant_logo::BLUE,
    tenant_profile::blank,
};

/// Um registro gravado direto no banco.
struct Planted<'a> {
    action: &'a str,
    actor: Option<Uuid>,
    entity: Option<(&'a str, Uuid)>,
    changes: Value,
    /// A hora, escrita em SQL.
    at: &'a str,
}

impl Default for Planted<'_> {
    fn default() -> Self {
        Self {
            action: "customer.created",
            actor: None,
            entity: None,
            changes: Value::Null,
            at: "now()",
        }
    }
}

impl Desk {
    async fn ask_audit(&self, query: &str) -> Reply {
        self.get(&format!("/audit{query}")).await
    }

    async fn audit(&self, query: &str) -> Value {
        let reply = self.ask_audit(query).await;
        assert_eq!(reply.status, StatusCode::OK, "{query}: {:?}", reply.body);
        reply.body
    }

    async fn plant_log(&self, log: Planted<'_>) -> Uuid {
        let id = Uuid::now_v7();
        let sql = format!(
            "INSERT INTO audit_logs
               (id, tenant_id, actor_user_id, action, entity_type, entity_id, changes, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, nullif($7, 'null')::jsonb, {})",
            log.at
        );
        let mut tx = self.app.db.context(Some(self.tenant.id), None).await;
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .bind(self.tenant.id)
            .bind(log.actor)
            .bind(log.action)
            .bind(log.entity.map(|(kind, _)| kind))
            .bind(log.entity.map(|(_, id)| id))
            .bind(log.changes.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        id
    }

    /// Todas as páginas, uma depois da outra.
    async fn walk(&self, filter: &str) -> Vec<Value> {
        let mut all = Vec::new();
        let mut query = format!("?{filter}");
        loop {
            let page = self.audit(&query).await;
            let items = page["items"].as_array().unwrap();
            assert!(items.len() <= 25);
            all.extend(items.iter().cloned());
            let Some(next) = page["next"].as_str() else {
                return all;
            };
            assert_eq!(items.len(), 25);
            assert_eq!(items[24]["id"], next);
            query = format!("?{filter}&before={next}");
        }
    }

    /// Faz o pedido e exige que dê certo.
    async fn done(&self, method: Method, rest: &str, body: Option<Value>) -> Reply {
        done(self.call(method.clone(), rest, body).await, rest)
    }
}

fn done(reply: Reply, what: &str) -> Reply {
    assert!(reply.status.is_success(), "{what}: {:?}", reply.body);
    reply
}

fn ids(items: &[Value]) -> Vec<&str> {
    items.iter().map(id).collect()
}

fn listed(page: &Value) -> Vec<&str> {
    ids(page["items"].as_array().unwrap())
}

fn unknown(reply: &Reply, field: &str) {
    assert_eq!(reply.problem(), (422, "validation"), "{field}");
    assert_eq!(reply.field_errors()[field], "unknown");
}

#[tokio::test]
async fn auditoria_so_para_quem_pode() {
    let desk = Desk::new().await;
    for (role, allowed) in [("admin", true), ("sales", false), ("viewer", false)] {
        let person = desk.app.joins(&desk.tenant, role).await;
        let reply = desk
            .call_as(&person.session, Method::GET, "/audit", None)
            .await;
        if allowed {
            assert_eq!(reply.status, StatusCode::OK, "{role}");
        } else {
            assert_eq!(reply.problem(), (403, "forbidden"), "{role}");
        }
    }
    let page = desk.audit("").await;
    let denied: Vec<_> = page["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["action"] == "access.denied")
        .map(|item| (&item["by"], &item["details"]["permission"]))
        .collect();
    let permission = json!("audit.read");
    assert_eq!(
        denied,
        [
            (&json!("viewer"), &permission),
            (&json!("sales"), &permission)
        ]
    );

    let other = Desk::new().await;
    let theirs = desk
        .call_as(&other.ana.session, Method::GET, "/audit", None)
        .await;
    let invented = desk
        .app
        .get("/v1/t/nao-existe/audit")
        .session(&other.ana.session)
        .await;
    assert_eq!(theirs.problem(), (404, "not-found"));
    assert_eq!(theirs.fingerprint(), invented.fingerprint());
    let path = format!("/v1/t/{}/audit", desk.tenant.slug);
    let anonymous = desk.app.get(&path).await;
    assert_eq!(anonymous.problem(), (401, "unauthenticated"));
}

#[tokio::test]
async fn nada_de_rede_nem_navegador() {
    let desk = Desk::new().await;
    let bia = desk.app.joins(&desk.tenant, "sales").await;
    desk.budget("Reforma").await;
    let rest = format!("/members/{}", bia.member);
    let role = json!({ "role": "viewer" });
    desk.done(Method::PATCH, &rest, Some(role)).await;
    let stored: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT encode(ip_hash, 'hex'), user_agent, request_id::text
         FROM audit_logs WHERE tenant_id = $1",
    )
    .bind(desk.tenant.id)
    .fetch_all(&desk.app.db.owner)
    .await
    .unwrap();
    assert_eq!(stored.len(), 3);

    let reply = desk.ask_audit("").await;
    assert_eq!(listed(&reply.body).len(), 3);
    let mut secrets = vec![
        "203.0.113.10".to_owned(),
        desk.tenant.id.to_string(),
        desk.ana.user.to_string(),
        desk.ana.member.to_string(),
        bia.user.to_string(),
        bia.member.to_string(),
        bia.email.clone(),
    ];
    for (ip, browser, request) in stored {
        assert_eq!(browser, "Navegador de teste");
        secrets.extend([ip, browser]);
        secrets.extend(request);
    }
    for secret in secrets {
        assert!(!reply.text.contains(&secret), "{secret}");
    }

    let spec = serde_json::to_value(api::openapi::spec()).unwrap();
    let schemas = spec["components"]["schemas"].as_object().unwrap();
    let names: BTreeSet<_> = schemas
        .iter()
        .filter(|(name, _)| name.starts_with("Audit"))
        .flat_map(|(_, schema)| schema["properties"].as_object().into_iter().flatten())
        .map(|(property, _)| property.as_str())
        .collect();
    assert!(names.contains("details") && names.contains("former"));
    let private = ["ip", "ip_hash", "user_agent", "request_id", "tenant_id"];
    for name in private.into_iter().chain(["user_id", "actor_user_id"]) {
        assert!(!names.contains(name), "{name}");
    }

    // Nem são lidos. Aqui, e não na resposta, porque lá só se vê o que saiu.
    let source = include_str!("../../src/modules/audit/repo.rs");
    for column in ["ip_hash", "user_agent", "request_id", ".*", "SELECT *"] {
        assert!(!source.contains(column), "{column}");
    }
}

/// Uma empresa criada pela API, como as de verdade.
async fn founded_by_api() -> Desk {
    let app = TestApp::new().await;
    let (user, email) = app.db.person("Ana").await;
    let session = app.session_for(user).await;
    let created = app
        .post("/v1/tenants", json!({ "name": "Ateliê" }))
        .session(&session)
        .await;
    let created = done(created, "criar a empresa");
    let slug = created.body["slug"].as_str().unwrap().to_owned();
    let mut tx = app.db.context(None, Some(user)).await;
    let tenant_id = sqlx::query_scalar("SELECT id FROM tenants WHERE slug = $1")
        .bind(&slug)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    drop(tx);
    let tenant = TestTenant {
        id: tenant_id,
        slug,
    };
    let (member, _) = app.db.membership(&tenant, user).await.unwrap();
    Desk {
        ana: Person {
            user,
            email,
            member,
            session: created.session(),
        },
        app,
        tenant,
        customer: Value::Null,
    }
}

async fn company_and_team(desk: &Desk) {
    // No Grátis não caberiam todos.
    for plan in ["team", "free"] {
        let body = Some(json!({ "plan": plan }));
        desk.done(Method::PUT, "/subscription", body).await;
    }
    desk.done(Method::DELETE, "/subscription/next", None).await;
    let name = json!({ "name": "Ateliê Lume" });
    desk.done(Method::PATCH, "", Some(name)).await;
    let profile = with(blank(), "phone", "(11) 98765-4321");
    desk.done(Method::PUT, "/profile", Some(profile)).await;
    desk.paint_logo(BLUE).await;
    desk.drop_logo().await;

    // Recusado: alguém de Vendas não muda o catálogo.
    let sales = desk.app.joins(&desk.tenant, "sales").await;
    let reply = desk
        .call_as(&sales.session, Method::POST, "/catalog", None)
        .await;
    assert_eq!(reply.problem(), (403, "forbidden"));

    let invitation = json!({ "email": unique_email("caio"), "role": "viewer" });
    let first = desk.add("/invitations", invitation).await;
    let resend = format!("/invitations/{}/resend", id(&first));
    desk.done(Method::POST, &resend, None).await;
    let open = desk.app.db.open_invitations(&desk.tenant).await;
    let rest = format!("/invitations/{}", open[0]);
    desk.done(Method::DELETE, &rest, None).await;
    let (bia, email) = desk.app.db.person("Bia").await;
    desk.add("/invitations", json!({ "email": email, "role": "sales" }))
        .await;
    let token = desk.app.last_link(&email).await;
    let session = desk.app.session_for(bia).await;
    let accepted = desk
        .app
        .post("/v1/invitations/accept", json!({ "token": token }))
        .session(&session)
        .await;
    let session = done(accepted, "aceitar o convite").session();
    let (member, _) = desk.app.db.membership(&desk.tenant, bia).await.unwrap();
    let rest = format!("/members/{member}");
    let role = json!({ "role": "viewer" });
    desk.done(Method::PATCH, &rest, Some(role)).await;
    let left = desk.call_as(&session, Method::POST, "/leave", None).await;
    done(left, "sair");
    let rest = format!("/members/{}", sales.member);
    desk.done(Method::DELETE, &rest, None).await;
}

/// Um cliente e um item do catálogo com tudo o que se faz neles, e outros dois excluídos.
async fn records(desk: &mut Desk) {
    desk.customer = desk.add("/customers", customer("Padaria Sol")).await;
    let one = format!("/customers/{}", id(&desk.customer));
    let changed = with(customer("Padaria Sol"), "phone", "(11) 3333-4444");
    let body = json!({ "revision": 1, "customer": changed });
    desk.done(Method::PUT, &one, Some(body)).await;
    let contact = json!({ "name": "Caio", "role": null, "email": null, "phone": null });
    let contacts = format!("{one}/contacts");
    let added = desk.add(&contacts, contact.clone()).await;
    let rest = format!("{contacts}/{}", id(&added));
    let changed = with(contact, "role", "Compras");
    desk.done(Method::PUT, &rest, Some(changed)).await;
    desk.done(Method::DELETE, &rest, None).await;

    let item = json!({
        "kind": "service", "code": null, "name": "Pintura", "description": null,
        "unit": "hora", "unit_price": "10.00",
    });
    let created = desk.add("/catalog", item.clone()).await;
    let two = format!("/catalog/{}", id(&created));
    let body = json!({ "revision": 1, "item": with(item.clone(), "unit_price", "12.00") });
    desk.done(Method::PUT, &two, Some(body)).await;
    for one in [one, two] {
        for action in ["archive", "restore"] {
            let rest = format!("{one}/{action}");
            desk.done(Method::POST, &rest, None).await;
        }
    }
    for (rest, data) in [("/customers", customer("Outro")), ("/catalog", item)] {
        let gone = desk.add(rest, data).await;
        let rest = format!("{rest}/{}", id(&gone));
        desk.done(Method::DELETE, &rest, None).await;
    }
}

async fn budgets_and_proposals(desk: &Desk) {
    let budget = desk.offer("Reforma").await;
    for rest in [
        format!("/budgets/{}/pdf", id(&budget)),
        format!("/budgets/{}/history", id(&budget)),
    ] {
        desk.done(Method::GET, &rest, None).await;
    }
    for action in ["archive", "restore"] {
        done(desk.act(&budget, action).await, action);
    }
    let copy = done(desk.act(&budget, "duplicate").await, "duplicar").body;
    let rest = format!("/budgets/{}", id(&copy));
    desk.done(Method::DELETE, &rest, None).await;

    let draft = desk.draft(&budget).await;
    let rest = format!("/proposals/{}", id(&draft));
    desk.done(Method::DELETE, &rest, None).await;
    let (first, _) = desk.sent(&budget).await;
    let rest = format!("/proposals/{}/pdf", id(&first));
    desk.done(Method::GET, &rest, None).await;
    link_of(&desk.on(&first, "link", None).await);
    done(desk.on(&first, "cancel", None).await, "cancelar");
    desk.sent(&budget).await;
    let (last, _) = desk.sent(&budget).await;
    done(desk.answers(&last, "approved", None).await, "responder");
}

/// Uma ação nova sem um lugar aqui falha: a lista do que foi feito é comparada com a do código.
#[tokio::test]
async fn toda_acao_vira_registro() {
    let mut desk = founded_by_api().await;
    company_and_team(&desk).await;
    records(&mut desk).await;
    budgets_and_proposals(&desk).await;

    let all = desk.walk("").await;
    let mut found: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for item in &all {
        let action = item["action"].as_str().unwrap();
        found.entry(action).or_default().push(item);
    }
    // As da administração do Moxeva não passam por aqui: `platform_tenants` e `suspension`.
    let expected: BTreeSet<_> = TenantAction::ALL
        .iter()
        .map(|action| action.key())
        .filter(|key| !key.starts_with("platform."))
        .collect();
    assert_eq!(found.keys().copied().collect::<BTreeSet<_>>(), expected);

    for (action, items) in &found {
        let (subject, _) = action.split_once('.').unwrap();
        for item in items {
            let by = match *action {
                "access.denied" => "sales",
                "invitation.accepted" | "member.left" => "Bia",
                _ => "Ana",
            };
            assert_eq!(item["by"], by, "{action}");
            let target = &item["target"];
            let kind = match subject {
                "customer" => json!("customer"),
                "catalog" => json!("catalog_item"),
                "budget" => json!("budget"),
                "proposal" => json!("proposal"),
                "member" => json!("person"),
                _ => Value::Null,
            };
            assert_eq!(target["kind"], kind, "{action}");
            match subject {
                "budget" | "proposal" => assert!(target["number"].is_i64(), "{action}"),
                "member" => assert!(target["id"].is_null() && target["name"].is_string()),
                _ => {}
            }
            assert_eq!(
                target["version"].is_i64(),
                subject == "proposal",
                "{action}"
            );
        }
    }

    // Do mais novo para o mais antigo: o último é o primeiro que aconteceu.
    let last = |action: &str| found[action].last().unwrap();
    for (action, field, value) in [
        (
            "tenant.updated",
            "name_change",
            json!({ "from": "Ateliê", "to": "Ateliê Lume" }),
        ),
        ("tenant.profile_updated", "fields", json!(["phone"])),
        (
            "subscription.changed",
            "plan_change",
            json!({ "from": "Grátis", "to": "Equipe" }),
        ),
        (
            "subscription.change_scheduled",
            "plan_change",
            json!({ "from": "Equipe", "to": "Grátis" }),
        ),
        (
            "subscription.change_canceled",
            "plan_change",
            json!({ "from": "Equipe", "to": "Grátis" }),
        ),
        ("access.denied", "permission", json!("catalog.write")),
        ("invitation.created", "role", json!("viewer")),
        ("invitation.accepted", "role", json!("sales")),
        (
            "member.role_changed",
            "role_change",
            json!({ "from": "sales", "to": "viewer" }),
        ),
        ("member.role_changed", "invitations_revoked", json!(0)),
        ("member.removed", "role", json!("sales")),
        ("customer.contact_updated", "fields", json!(["role"])),
        (
            "catalog.updated",
            "price_change",
            json!({ "from": "10.00", "to": "12.00" }),
        ),
        (
            "budget.updated",
            "total_change",
            json!({ "from": "0.00", "to": "45.00" }),
        ),
        ("budget.deleted", "amount", json!("45.00")),
        ("proposal.sent", "amount", json!("45.00")),
        ("proposal.answered", "decision", json!("approved")),
    ] {
        assert_eq!(last(action)["details"][field], value, "{action} {field}");
    }
    assert_eq!(found["budget.created"][0]["details"]["copied_from"], 1);
    assert_eq!(found["proposal.sent"][0]["details"]["replaced"], 2);
    assert_eq!(
        last("customer.updated")["target"],
        json!({
            "kind": "customer", "id": desk.customer["id"], "name": "Padaria Sol",
            "number": null, "version": null,
        })
    );
    assert_eq!(last("catalog.updated")["target"]["name"], "Pintura");
    assert_eq!(last("member.removed")["target"]["name"], "sales");

    // Cada assunto traz as ações dele e nenhuma outra.
    let mut total = 0;
    for (name, subject) in [
        ("company", Subject::Company),
        ("team", Subject::Team),
        ("customers", Subject::Customers),
        ("catalog", Subject::Catalog),
        ("budgets", Subject::Budgets),
        ("proposals", Subject::Proposals),
    ] {
        let actions: BTreeSet<_> = subject.actions().into_iter().collect();
        let part = desk.walk(&format!("subject={name}")).await;
        let expected: Vec<_> = all
            .iter()
            .filter(|item| actions.contains(item["action"].as_str().unwrap()))
            .cloned()
            .collect();
        assert_eq!(part, expected, "{name}");
        total += part.len();
    }
    assert_eq!(total, all.len());
}

#[tokio::test]
async fn todo_campo_gravado_e_conhecido() {
    let desk = Desk::new().await;
    let address = json!({
        "postal_code": "01310100", "street": "Rua das Flores", "number": "10",
        "complement": null, "district": "Centro", "city": "São Paulo", "state": "SP",
    });
    let profile = json!({
        "legal_name": "Ateliê Ltda", "document": "12ABC34501DE35", "email": "a@lume.example",
        "phone": "(11) 98765-4321", "address": address, "proposal_terms": "Em 2 vezes.",
    });
    desk.done(Method::PUT, "/profile", Some(profile)).await;

    let full = json!({
        "kind": "person", "name": "Padaria", "document": CPF, "email": "b@lume.example",
        "phone": "(11) 98765-4321", "address": address, "notes": "Portão azul",
    });
    let company = with(with(full.clone(), "kind", "company"), "document", "");
    for (revision, data) in [(1, full), (2, company)] {
        let body = json!({ "revision": revision, "customer": data });
        let rest = format!("/customers/{}", id(&desk.customer));
        desk.done(Method::PUT, &rest, Some(body)).await;
    }
    let contact = json!({
        "name": "Caio", "role": "Compras", "email": "c@lume.example", "phone": "(11) 3333-4444",
    });
    let contacts = format!("/customers/{}/contacts", id(&desk.customer));
    desk.add(&contacts, contact).await;

    let item = |kind: &str, unit: &str, price: &str| {
        json!({
            "kind": kind, "code": "P-1", "name": "Pintura", "description": "Com tinta",
            "unit": unit, "unit_price": price,
        })
    };
    let created = desk.add("/catalog", item("service", "hora", "10.00")).await;
    let body = json!({ "revision": 1, "item": item("product", "un", "11.00") });
    let rest = format!("/catalog/{}", id(&created));
    desk.done(Method::PUT, &rest, Some(body)).await;

    let other = desk.add("/customers", customer("Outro")).await;
    let budget = desk.budget("Reforma").await;
    let valid_until = day(&desk, 5).await;
    let data = json!({
        "customer_id": other["id"], "title": "Pintura", "notes": "Interno",
        "valid_until": valid_until, "items": three_items(),
        "discount": { "kind": "percent", "value": "7.5" },
    });
    let budget = desk.save(&budget, data).await;
    let draft = desk.draft(&budget).await;
    let data = json!({
        "title": "Proposta", "intro": "Olá", "terms": "À vista", "valid_until": day(&desk, 9).await,
    });
    assert_ne!(data, texts(&draft));
    done(desk.put_proposal(&draft, data).await, "proposta");

    let known = desk.walk("").await;
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT changes->>'fields' FROM audit_logs
         WHERE tenant_id = $1 ORDER BY created_at DESC, id DESC",
    )
    .bind(desk.tenant.id)
    .fetch_all(&desk.app.db.owner)
    .await
    .unwrap()
    .into_iter()
    .map(|fields: Option<String>| fields.unwrap_or_else(|| "[]".to_owned()))
    .collect();
    assert_eq!(known.len(), stored.len());
    let mut seen = BTreeSet::new();
    for (item, stored) in known.iter().zip(stored) {
        let stored: Value = stored.parse().unwrap();
        assert_eq!(item["details"]["fields"], stored, "{}", item["action"]);
        seen.extend(stored.as_array().unwrap().iter().map(ToString::to_string));
    }
    // A lista do contrato não tem um campo que nada grava.
    let spec = serde_json::to_value(api::openapi::spec()).unwrap();
    let listed = spec["components"]["schemas"]["AuditField"]["enum"].clone();
    let listed: BTreeSet<_> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(seen, listed);
}

#[tokio::test]
async fn filtra_por_pessoa() {
    let desk = Desk::new().await;
    let bia = desk.app.joins(&desk.tenant, "sales").await;
    let quiet = desk.app.joins(&desk.tenant, "viewer").await;
    let rest = "/customers";
    let created = desk
        .call_as(&bia.session, Method::POST, rest, Some(customer("Da Bia")))
        .await;
    done(created, rest);
    let body = Some(desk.heading("Da Bia"));
    let created = desk
        .call_as(&bia.session, Method::POST, "/budgets", body)
        .await;
    done(created, "/budgets");
    done(
        desk.call_as(&bia.session, Method::POST, "/leave", None)
            .await,
        "sair",
    );

    let page = desk.audit("").await;
    let people = page["people"].as_array().unwrap();
    let names: Vec<_> = people
        .iter()
        .map(|person| {
            (
                person["name"].as_str().unwrap(),
                person["former"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(names, [("owner", false), ("sales", true)]);
    assert_ne!(quiet.user, bia.user);

    let theirs: Vec<_> = page["items"].as_array().unwrap()[..3].to_vec();
    assert!(theirs.iter().all(|item| item["by"] == "sales"));
    // Serve qualquer registro dela, e o que foi pedido é o que volta.
    let options = ids(&theirs).into_iter().chain([id(&people[1])]);
    for actor in options {
        let found = desk.audit(&format!("?actor={actor}")).await;
        assert_eq!(found["items"], json!(theirs));
        assert_eq!(found["people"][1]["id"], actor);
        assert_eq!(found["people"][0], people[0]);
    }
    let actor = id(&people[1]);
    let both = desk
        .audit(&format!("?actor={actor}&subject=customers"))
        .await;
    assert_eq!(both["items"], json!([theirs[2]]));
    let none = desk.audit(&format!("?actor={actor}&subject=catalog")).await;
    assert_eq!(none["items"], json!([]));
    assert_eq!(none["next"], Value::Null);
}

#[tokio::test]
async fn pessoa_e_ponto_de_outra_empresa() {
    let (desk, other) = (Desk::new().await, Desk::new().await);
    let theirs = other.audit("").await;
    let theirs = listed(&theirs)[0];
    let nobody = desk.plant_log(Planted::default()).await.to_string();
    for field in ["actor", "before"] {
        let [real, invented, broken] = [theirs, UNKNOWN, "abc"]
            .map(|value| format!("?{field}={value}"))
            .map(|query| async { desk.ask_audit(&{ query }).await });
        let (real, invented, broken) = tokio::join!(real, invented, broken);
        unknown(&real, field);
        assert_eq!(real.fingerprint(), invented.fingerprint());
        assert_eq!(real.fingerprint(), broken.fingerprint());
    }
    // Um registro sem ninguém não aponta para pessoa nenhuma.
    unknown(&desk.ask_audit(&format!("?actor={nobody}")).await, "actor");
    desk.audit(&format!("?before={nobody}")).await;
}

#[tokio::test]
async fn periodo_e_o_dia_de_sao_paulo() {
    let desk = Desk::new().await;
    let at = |days: i32, time: &str| {
        format!("((app_today() - {days}) + '{time}'::time) AT TIME ZONE 'America/Sao_Paulo'")
    };
    let mut planted = Vec::new();
    for (days, time) in [
        (11, "23:59:59.999999"),
        (10, "00:00"),
        (10, "23:59:59.999999"),
        (9, "00:00"),
    ] {
        let at = &at(days, time);
        let log = Planted {
            at,
            ..Planted::default()
        };
        planted.push(desk.plant_log(log).await.to_string());
    }
    let (before, that, after) = (
        day(&desk, -11).await,
        day(&desk, -10).await,
        day(&desk, -9).await,
    );
    let mut newest = planted.clone();
    newest.reverse();
    for (query, expected) in [
        (format!("?from={that}&to={that}"), &newest[1..3]),
        (format!("?from={before}&to={before}"), &newest[3..]),
        (format!("?from={after}&to={after}"), &newest[..1]),
        (format!("?to={that}"), &newest[1..]),
        (
            format!("?from={before}&to={after}&subject=customers"),
            &newest[..],
        ),
    ] {
        assert_eq!(listed(&desk.audit(&query).await), *expected, "{query}");
    }
    // Aberto no fim: os quatro e o cliente cadastrado agora.
    let open = desk.audit(&format!("?from={that}")).await;
    assert_eq!(listed(&open).len(), 4);
    assert_eq!(listed(&open)[1..], newest[..3]);

    for (query, field, code) in [
        (format!("?from={that}&to={before}"), "to", "before_start"),
        ("?from=2026-02-30".to_owned(), "from", "invalid_date"),
        ("?to=ontem".to_owned(), "to", "invalid_date"),
        ("?subject=senhas".to_owned(), "subject", "invalid"),
    ] {
        let reply = desk.ask_audit(&query).await;
        assert_eq!(reply.problem(), (422, "validation"), "{query}");
        assert_eq!(reply.field_errors()[field], code, "{query}");
    }
}

#[tokio::test]
async fn so_o_ultimo_ano() {
    let desk = Desk::new().await;
    let mut planted = Vec::new();
    for at in [
        "now() - interval '1 year 2 days'",
        "now() - interval '1 year 1 day'",
        "now() - interval '1 year' + interval '1 day'",
    ] {
        let log = Planted {
            at,
            actor: Some(desk.ana.user),
            ..Planted::default()
        };
        planted.push(desk.plant_log(log).await.to_string());
    }
    let [_, old, recent] = &planted[..] else {
        unreachable!()
    };
    let far = day(&desk, -800).await;
    for query in [
        String::new(),
        format!("?from={far}"),
        "?subject=customers".to_owned(),
        format!("?subject=customers&from={far}"),
        format!("?actor={old}&from={far}"),
    ] {
        let page = desk.audit(&query).await;
        assert_eq!(listed(&page).len(), 2, "{query}");
        assert_eq!(listed(&page)[1], recent, "{query}");
    }
    for query in [
        format!("?before={recent}"),
        format!("?before={old}&from={far}"),
        format!("?before={recent}&actor={recent}"),
        format!("?to={}", day(&desk, -380).await),
    ] {
        assert_eq!(desk.audit(&query).await["items"], json!([]), "{query}");
    }
}

#[tokio::test]
async fn paginas_sem_pular_nem_repetir() {
    let desk = Desk::new().await;
    let mut tx = desk.app.db.context(Some(desk.tenant.id), None).await;
    // 30 no mesmo instante, de duas ações, e 29 um minuto depois do outro. Com o cliente, são 60.
    sqlx::query(
        "INSERT INTO audit_logs (id, tenant_id, actor_user_id, action, created_at)
         SELECT gen_random_uuid(), $1, $2,
                CASE WHEN n % 2 = 0 THEN 'customer.updated' ELSE 'customer.archived' END,
                now() - interval '1 day' - greatest(n - 30, 0) * interval '1 minute'
         FROM generate_series(1, 59) n",
    )
    .bind(desk.tenant.id)
    .bind(desk.ana.user)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let expected: Vec<String> = sqlx::query_scalar(
        "SELECT id::text FROM audit_logs WHERE tenant_id = $1 ORDER BY created_at DESC, id DESC",
    )
    .bind(desk.tenant.id)
    .fetch_all(&desk.app.db.owner)
    .await
    .unwrap();
    assert_eq!(expected.len(), 60);

    let actor = &expected[0];
    let from = day(&desk, -30).await;
    let filters = [
        String::new(),
        "subject=customers".to_owned(),
        format!("actor={actor}"),
        format!("actor={actor}&subject=customers"),
        format!("from={from}"),
    ];
    let mut second = Vec::new();
    for filter in &filters {
        assert_eq!(ids(&desk.walk(filter).await), expected, "{filter}");
        let query = format!("?{filter}&before={}", expected[24]);
        second.push((query.clone(), desk.audit(&query).await));
    }
    // Um registro novo não empurra ninguém para a página seguinte.
    desk.add("/customers", customer("Novo")).await;
    for (query, before) in second {
        assert_eq!(desk.audit(&query).await["items"], before["items"]);
    }
    // Com 25 certos, não há página seguinte.
    let last = desk.audit(&format!("?before={}", expected[34])).await;
    assert_eq!(listed(&last).len(), 25);
    assert_eq!(last["next"], Value::Null);
}

#[tokio::test]
async fn registro_que_ainda_existe() {
    let desk = Desk::new().await;
    let target = |page: &Value, index: usize| page["items"][index]["target"].clone();
    let one = format!("/customers/{}", id(&desk.customer));
    let page = desk.audit("").await;
    assert_eq!(target(&page, 0)["name"], "Cliente");
    assert_eq!(target(&page, 0)["id"], desk.customer["id"]);

    let body = json!({ "revision": 1, "customer": customer("Padaria Sol") });
    desk.done(Method::PUT, &one, Some(body)).await;
    let page = desk.audit("").await;
    for index in [0, 1] {
        assert_eq!(target(&page, index)["name"], "Padaria Sol");
    }

    let budget = desk.budget("Reforma").await;
    let data = with(content(&budget), "title", "Pintura");
    desk.save(&budget, data).await;
    let rest = format!("/budgets/{}", id(&budget));
    desk.done(Method::DELETE, &rest, None).await;
    desk.done(Method::DELETE, &one, None).await;
    let page = desk.audit("").await;
    let gone = |kind: &str, number: Value| json!({ "kind": kind, "id": null, "name": null, "number": number, "version": null });
    let targets: Vec<_> = (0..6).map(|index| target(&page, index)).collect();
    assert_eq!(
        targets,
        [
            gone("customer", Value::Null),
            gone("budget", json!(1)),
            // A edição não guarda o número.
            gone("budget", Value::Null),
            gone("budget", json!(1)),
            gone("customer", Value::Null),
            gone("customer", Value::Null),
        ]
    );
}

#[tokio::test]
async fn conta_que_nao_existe() {
    let desk = Desk::new().await;
    let someone = Uuid::now_v7();
    let log = Planted {
        actor: Some(someone),
        action: "member.removed",
        entity: Some(("user", someone)),
        ..Planted::default()
    };
    let planted = desk.plant_log(log).await.to_string();
    for query in [String::new(), format!("?actor={planted}")] {
        let page = desk.audit(&query).await;
        let item = &page["items"][0];
        assert_eq!(id(item), planted);
        assert_eq!(item["by"], Value::Null);
        assert_eq!(item["target"]["kind"], "person");
        assert_eq!(item["target"]["name"], Value::Null);
        assert_eq!(page["people"].as_array().unwrap().len(), 1);
        assert_eq!(page["people"][0]["name"], "owner");
    }
}

#[tokio::test]
async fn acao_e_formato_desconhecidos() {
    let desk = Desk::new().await;
    let strange = json!({
        "fields": "senha", "total": 1, "ip": "203.0.113.10", "plan": { "from": "x", "to": "free" },
    });
    let odd = desk
        .plant_log(Planted {
            changes: strange,
            ..Planted::default()
        })
        .await;
    let new = desk
        .plant_log(Planted {
            action: "robot.started",
            entity: Some(("robot", Uuid::now_v7())),
            changes: json!({ "segredo": "x" }),
            ..Planted::default()
        })
        .await;
    let page = desk.audit("").await;
    assert_eq!(listed(&page)[..2], [new.to_string(), odd.to_string()]);
    let [new, odd] = [0, 1].map(|index| &page["items"][index]);
    assert_eq!(
        (&new["action"], &new["target"]),
        (&json!(null), &json!(null))
    );
    assert_eq!(odd["action"], "customer.created");
    for item in [new, odd] {
        for (key, value) in item["details"].as_object().unwrap() {
            let empty = match key.as_str() {
                "fields" => json!([]),
                "reason_changed" => json!(false),
                _ => json!(null),
            };
            assert_eq!(value, &empty, "{key}");
        }
    }
    // Sem saber o assunto, ela não aparece em nenhum.
    let page = desk.audit("?subject=customers").await;
    assert_eq!(listed(&page)[0], id(odd));
}
