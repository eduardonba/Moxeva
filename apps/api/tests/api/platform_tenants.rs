//! O que a administração do Moxeva vê e muda nas empresas.
use api::shared::audit::PlatformAction;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    budgets::{Desk, id},
    common::{
        TestTenant,
        app::{Admin, Reply, TestApp},
        options, prepared_pool, unique_email,
    },
    customers::customer,
};

/// Quem administra, e os pedidos dela.
pub struct Office<'a> {
    pub app: &'a TestApp,
    pub admin: Admin,
}

impl<'a> Office<'a> {
    pub async fn of(app: &'a TestApp) -> Self {
        let admin = app.platform_admin().await;
        Self { app, admin }
    }

    pub async fn call(&self, method: Method, rest: &str, body: Option<Value>) -> Reply {
        let path = format!("/v1/admin{rest}");
        self.app.as_admin(method, &path, body, &self.admin).await
    }

    pub async fn get(&self, rest: &str) -> Value {
        let reply = self.call(Method::GET, rest, None).await;
        assert_eq!(reply.status, StatusCode::OK, "{rest}: {:?}", reply.body);
        reply.body
    }

    pub async fn open(&self, tenant: &TestTenant) -> Value {
        self.get(&format!("/tenants/{}", tenant.slug)).await
    }

    pub async fn ask_plan(&self, tenant: &TestTenant, plan: &str) -> Reply {
        let rest = format!("/tenants/{}/plan", tenant.slug);
        self.call(Method::PUT, &rest, Some(json!({ "plan": plan })))
            .await
    }

    /// O que esta pessoa fez, em ordem: ação, empresa e mudanças.
    pub async fn log(&self) -> Vec<(String, Option<Uuid>, Value)> {
        let events: Vec<(String, Option<Uuid>, Option<String>)> = sqlx::query_as(
            "SELECT action, entity_id, changes::text FROM audit_logs
             WHERE tenant_id IS NULL AND actor_user_id = $1 ORDER BY id",
        )
        .bind(self.admin.user)
        .fetch_all(&self.app.db.admin)
        .await
        .unwrap();
        events
            .into_iter()
            .map(|(action, entity, changes)| {
                let changes = changes.map_or(Value::Null, |text| text.parse().unwrap());
                (action, entity, changes)
            })
            .collect()
    }

    async fn search(&self, query: &str) -> Vec<String> {
        let page = self.get(&format!("/tenants?{query}")).await;
        slugs(&page)
    }
}

fn slugs(page: &Value) -> Vec<String> {
    let items = page["items"].as_array().unwrap();
    items
        .iter()
        .map(|item| item["slug"].as_str().unwrap().to_owned())
        .collect()
}

/// As linhas que a administração deixou na auditoria da empresa.
pub async fn left_for(app: &TestApp, tenant: &TestTenant) -> Vec<(String, Option<Uuid>, Value)> {
    let events = app.db.events(tenant.id).await;
    events
        .into_iter()
        .filter(|(action, ..)| action.starts_with("platform."))
        .collect()
}

fn keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<_> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

#[tokio::test]
async fn lista_mostra_so_o_combinado() {
    let desk = Desk::free().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    app.db.suspend(tenant.id, "security").await;
    let office = Office::of(app).await;
    let page = office.get(&format!("/tenants?q={}", tenant.slug)).await;
    assert_eq!(
        (&page["page"], &page["page_size"], &page["total"]),
        (&json!(1), &json!(25), &json!(1))
    );
    let item = &page["items"][0];
    assert!(item["created_at"].as_str().unwrap().ends_with('Z'));
    let since = item["suspension"]["since"].as_str().unwrap();
    let dates = json!({ "created_at": item["created_at"], "since": since });
    assert_eq!(
        *item,
        json!({
            "slug": tenant.slug,
            "name": "Empresa de teste",
            "created_at": dates["created_at"],
            "plan": {
                "key": "free", "name": "Grátis", "price_monthly": "0.00",
                "max_members": 2, "max_customers": 50, "max_proposals_month": 10,
            },
            "next_plan": null,
            "usage": { "members": 1, "customers": 1, "proposals": 0 },
            "suspension": { "since": dates["since"], "reason": "security" },
            "owners": [{ "name": "owner", "email": desk.ana.email }],
        })
    );
    // Aberta, a mesma empresa: nada a mais.
    assert_eq!(office.open(tenant).await, *item);
    for secret in [tenant.id, desk.ana.user] {
        assert!(!page.to_string().contains(&secret.to_string()));
    }
    app.db.reactivate(tenant.id).await;
    assert_eq!(office.open(tenant).await["suspension"], Value::Null);
}

#[tokio::test]
async fn uso_igual_ao_que_o_dono_ve() {
    let desk = Desk::new().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let db = &app.db;
    // Um convite vencido, um cancelado e um em aberto.
    for (change, email) in [(true, "vencido"), (false, "aberto")] {
        db.invite(tenant, desk.ana.user, &unique_email(email), "sales")
            .await;
        if change {
            db.expire_invitations(tenant).await;
        }
    }
    app.joins(tenant, "sales").await;
    // Um cliente arquivado.
    let old = desk.add("/customers", customer("Velho")).await;
    let rest = format!("/customers/{}/archive", id(&old));
    assert_eq!(
        desk.call(Method::POST, &rest, None).await.status,
        StatusCode::NO_CONTENT
    );
    // Propostas deste mês e do passado, e uma com a versão 2.
    db.fill_proposals(tenant, 3, "now()").await;
    db.fill_proposals(
        tenant,
        2,
        "date_trunc('month', app_today()::timestamp) AT TIME ZONE 'America/Sao_Paulo'
         - interval '1 second'",
    )
    .await;
    let budget = desk.offer("Reforma").await;
    desk.sent(&budget).await;
    desk.sent(&budget).await;

    let seen = desk.subscription().await;
    assert_eq!(
        seen["usage"],
        json!({ "members": 3, "customers": 1, "proposals": 4 })
    );
    let office = Office::of(app).await;
    let page = office.get(&format!("/tenants?q={}", tenant.slug)).await;
    assert_eq!(page["items"][0]["usage"], seen["usage"]);
    assert_eq!(page["items"][0]["plan"], seen["plan"]);
}

#[tokio::test]
async fn busca_filtros_e_paginas() {
    let app = TestApp::new().await;
    let office = Office::of(&app).await;
    let db = &app.db;
    // Uma palavra só deste teste: o banco tem as empresas de todos os outros.
    let word = format!("zq{}", &Uuid::now_v7().simple().to_string()[20..]);
    let (user, email) = db.person("Dona").await;
    let first = db
        .tenant_named(user, &format!("Ótica São João {word}"))
        .await;
    let second = db
        .tenant_named(db.user().await, &format!("Padaria 100% {word}"))
        .await;
    let third = db
        .tenant_named(db.user().await, &format!("Feira_livre {word}"))
        .await;
    db.set_plan(&second, "free").await;
    db.suspend(third.id, "abuse").await;
    let [first, second, third] = [&first.slug, &second.slug, &third.slug].map(String::clone);

    // Mais novas primeiro. O nome inteiro ou um pedaço, com ou sem acento e maiúsculas.
    let all = [&third, &second, &first].map(String::clone);
    assert_eq!(office.search(&format!("q={word}")).await, all);
    for typed in [
        format!("%C3%B3tica%20s%C3%A3o%20jo%C3%A3o%20{word}"),
        format!("OTICA+SAO+JOAO+{word}"),
        format!("jo%C3%83o%20{word}"),
        // No endereço e no e-mail do Dono.
        first.clone(),
        first.to_uppercase(),
        email.replace('@', "%40"),
    ] {
        let found = office.search(&format!("q={typed}")).await;
        assert_eq!(found, std::slice::from_ref(&first), "{typed}");
    }
    // Curingas do banco valem como texto.
    for (typed, found) in [
        (format!("100%25%20{word}"), vec![second.clone()]),
        (format!("feira_livre%20{word}"), vec![third.clone()]),
        (format!("feira%25livre%20{word}"), vec![]),
        (format!("padaria_100%25%20{word}"), vec![]),
        (format!("{word}%5C"), vec![]),
        (format!("{word}'"), vec![]),
    ] {
        assert_eq!(office.search(&format!("q={typed}")).await, found, "{typed}");
    }
    for (filter, found) in [
        ("plan=free", vec![&second]),
        ("plan=team", vec![&third, &first]),
        ("plan=professional", vec![]),
        ("state=suspended", vec![&third]),
        ("state=active", vec![&second, &first]),
        ("plan=team&state=active", vec![&first]),
        ("plan=free&state=suspended", vec![]),
    ] {
        let page = office.get(&format!("/tenants?q={word}&{filter}")).await;
        assert_eq!(slugs(&page).iter().collect::<Vec<_>>(), found, "{filter}");
        assert_eq!(page["total"], found.len(), "{filter}");
    }
    for (query, field) in [
        ("plan=gold", "plan"),
        ("page=0", "page"),
        (&*format!("q={}", "a".repeat(121)), "q"),
    ] {
        let reply = office
            .call(Method::GET, &format!("/tenants?{query}"), None)
            .await;
        assert_eq!(reply.problem(), (422, "validation"), "{query}");
        assert!(reply.field_errors().contains_key(field), "{query}");
    }
    let reply = office.call(Method::GET, "/tenants?state=x", None).await;
    assert_eq!(reply.problem(), (422, "validation"));

    // 26 no total: a segunda página tem uma, a mais antiga, e uma além da última mostra a última.
    for n in 0..23 {
        db.tenant_named(user, &format!("Filial {n} {word}")).await;
    }
    let page = office.get(&format!("/tenants?q={word}")).await;
    assert_eq!((slugs(&page).len(), &page["total"]), (25, &json!(26)));
    for asked in [2, 9] {
        let page = office.get(&format!("/tenants?q={word}&page={asked}")).await;
        assert_eq!(
            (slugs(&page), &page["page"]),
            (vec![first.clone()], &json!(2))
        );
    }
}

#[tokio::test]
async fn so_os_donos_aparecem() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let mut others = Vec::new();
    for role in ["admin", "sales", "viewer"] {
        others.push(app.joins(&tenant, role).await.email);
    }
    let (zeca, email) = app.db.person("Ângela").await;
    app.db.join(&tenant, zeca, "owner").await;
    let office = Office::of(&app).await;
    assert_eq!(
        office.open(&tenant).await["owners"],
        json!([{ "name": "Ângela", "email": email }, { "name": "owner", "email": ana.email }])
    );
    // Nem a busca conta que elas participam.
    for email in others {
        let query = format!("q={}", email.replace('@', "%40"));
        assert_eq!(office.search(&query).await, [""; 0], "{email}");
    }
}

#[tokio::test]
async fn abrir_a_empresa_e_registrado() {
    let app = TestApp::new().await;
    let (tenant, ana) = app.founded().await;
    let office = Office::of(&app).await;
    let before = app.db.events(tenant.id).await;
    office.get(&format!("/tenants?q={}", tenant.slug)).await;
    assert_eq!(office.log().await, []);
    office.open(&tenant).await;
    office.open(&tenant).await;
    let viewed = (
        "platform.tenant_viewed".to_owned(),
        Some(tenant.id),
        Value::Null,
    );
    assert_eq!(office.log().await, [viewed.clone(), viewed]);
    // A empresa não fica sabendo.
    assert_eq!(app.db.events(tenant.id).await, before);
    let page = app
        .get(&format!("/v1/t/{}/audit", tenant.slug))
        .session(&ana.session)
        .await;
    assert!(!page.text.contains("platform."), "{}", page.text);

    // Uma que não existe não é registrada, nem uma com o endereço malformado.
    for slug in ["nao-existe", "NAO", "%00", "%FF", "a%2Fb"] {
        for (method, rest) in [(Method::GET, ""), (Method::PUT, "/plan")] {
            let path = format!("/tenants/{slug}{rest}");
            let reply = office
                .call(method, &path, Some(json!({ "plan": "free" })))
                .await;
            assert_eq!(reply.problem(), (404, "not-found"), "{path}");
        }
    }
    assert_eq!(office.log().await.len(), 2);
}

fn change(from: &str, to: &str) -> Value {
    json!({ "plan": { "from": from, "to": to } })
}

#[tokio::test]
async fn troca_vale_na_hora_e_apaga_a_marcada() {
    let desk = Desk::new().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let office = Office::of(app).await;
    let mut changed = Vec::new();
    // O Dono marca a descida; a administração desce mais, na hora. Depois, sobe.
    let marked = desk.choose("professional").await;
    assert_eq!(marked["next"]["plan"], "professional");
    let mut from = "team";
    for to in ["free", "professional", "team"] {
        let reply = office.ask_plan(tenant, to).await;
        assert_eq!(reply.status, StatusCode::OK, "{to}: {:?}", reply.body);
        assert_eq!(reply.body["plan"]["key"], to);
        assert_eq!(reply.body["next_plan"], Value::Null);
        let seen = desk.subscription().await;
        assert_eq!(
            (&seen["plan"]["key"], &seen["next"]),
            (&json!(to), &Value::Null)
        );
        changed.push(change(from, to));
        from = to;
        // Pedir o que já vale não muda nem registra.
        let again = office.ask_plan(tenant, to).await;
        assert_eq!(again.body, reply.body);
    }
    // Nem apaga a troca que o Dono marcou.
    desk.choose("free").await;
    let kept = office.ask_plan(tenant, "team").await.body;
    assert_eq!(kept["next_plan"]["plan"], "free");
    assert_eq!(kept["next_plan"]["name"], "Grátis");
    assert_eq!(kept["next_plan"], desk.subscription().await["next"]);

    // Uma que já venceu é o plano de hoje, e é dele que a troca sai.
    desk.reach_next_month().await;
    let now = office.open(tenant).await;
    assert_eq!(
        (&now["plan"]["key"], &now["next_plan"]),
        (&json!("free"), &Value::Null)
    );
    assert_eq!(office.ask_plan(tenant, "free").await.status, StatusCode::OK);
    office.ask_plan(tenant, "professional").await;
    changed.push(change("free", "professional"));
    assert_eq!(desk.subscription().await["plan"]["key"], "professional");

    let key = PlatformAction::PlanChanged.key().to_owned();
    let log: Vec<_> = office.log().await;
    let log: Vec<_> = log.into_iter().filter(|event| event.0 == key).collect();
    let expected: Vec<_> = changed
        .iter()
        .map(|changes| (key.clone(), Some(tenant.id), changes.clone()))
        .collect();
    assert_eq!(log, expected);
    let expected: Vec<_> = changed
        .into_iter()
        .map(|changes| (key.clone(), None, changes))
        .collect();
    assert_eq!(left_for(app, tenant).await, expected);

    let reply = office.ask_plan(tenant, "gold").await;
    assert_eq!(reply.problem(), (422, "validation"));
    assert_eq!(reply.field_errors()["plan"], "unknown");
}

/// Uma ordem ou a outra, nunca metade: o plano de cada registro é o que valia na hora.
#[tokio::test]
async fn troca_concorrente_com_o_dono() {
    let desk = Desk::free().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let office = Office::of(app).await;
    let gate = app.db.lock_subscription(tenant).await;
    let (by_owner, by_moxeva) = app
        .db
        .race(
            gate,
            desk.ask_plan("professional"),
            office.ask_plan(tenant, "team"),
        )
        .await;
    assert_eq!(by_owner.status, StatusCode::OK, "{:?}", by_owner.body);
    assert_eq!(by_moxeva.status, StatusCode::OK, "{:?}", by_moxeva.body);
    let events: Vec<_> = app
        .db
        .events(tenant.id)
        .await
        .into_iter()
        .filter(|(action, ..)| action.contains("change"))
        .map(|(action, _, changes)| (action, changes["plan"].clone()))
        .collect();
    let plan = |from: &str, to: &str| json!({ "from": from, "to": to });
    let owner_first = [
        (
            "subscription.changed".to_owned(),
            plan("free", "professional"),
        ),
        (
            "platform.plan_changed".to_owned(),
            plan("professional", "team"),
        ),
    ];
    let moxeva_first = [
        ("platform.plan_changed".to_owned(), plan("free", "team")),
        (
            "subscription.change_scheduled".to_owned(),
            plan("team", "professional"),
        ),
    ];
    let seen = desk.subscription().await;
    assert_eq!(seen["plan"]["key"], "team");
    if events == owner_first {
        assert_eq!(seen["next"], Value::Null);
    } else {
        assert_eq!(events, moxeva_first);
        assert_eq!(seen["next"]["plan"], "professional");
    }
}

#[tokio::test]
async fn empresa_ve_moxeva_sem_nome() {
    let desk = Desk::new().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let office = Office::of(app).await;
    office.ask_plan(tenant, "free").await;
    let page = desk.get("/audit").await.body;
    let item = &page["items"][0];
    assert_eq!(item["action"], "platform.plan_changed");
    assert_eq!(item["by"], Value::Null);
    assert_eq!(item["target"], Value::Null);
    assert_eq!(
        item["details"]["plan_change"],
        json!({ "from": "Equipe", "to": "Grátis" })
    );
    // Quem administra não vira alguém da empresa no filtro por pessoa.
    assert_eq!(page["people"].as_array().unwrap().len(), 1);
    let filtered = desk.get("/audit?subject=company").await.body;
    assert_eq!(filtered["items"][0], *item);
    // Nem no banco há o que vazar.
    let traces: (Option<Uuid>, Option<Vec<u8>>, Option<String>, Option<Uuid>) = sqlx::query_as(
        "SELECT actor_user_id, ip_hash, user_agent, request_id FROM audit_logs
         WHERE tenant_id = $1 AND action = 'platform.plan_changed'",
    )
    .bind(tenant.id)
    .fetch_one(&app.db.owner)
    .await
    .unwrap();
    assert_eq!(traces, (None, None, None, None));
}

#[tokio::test]
async fn registros_da_administracao() {
    let desk = Desk::new().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let office = Office::of(app).await;
    office.open(tenant).await;
    office.ask_plan(tenant, "free").await;
    // Os de outros testes entram no meio: só os desta empresa contam.
    let mut mine = Vec::new();
    let first = office.get("/audit").await;
    let pages = first["total"].as_i64().unwrap() / 25 + 1;
    for page in 1..=pages.min(8) {
        let page = office.get(&format!("/audit?page={page}")).await;
        for item in page["items"].as_array().unwrap() {
            assert_eq!(
                keys(item),
                [
                    "action",
                    "at",
                    "by",
                    "person",
                    "plan_change",
                    "previous_reason",
                    "reason",
                    "tenant"
                ]
            );
            if item["tenant"]["slug"] == tenant.slug.as_str() && !mine.contains(item) {
                mine.push(item.clone());
            }
        }
    }
    assert_eq!(mine.len(), 2, "{mine:?}");
    assert_eq!(mine[0]["action"], "platform.plan_changed");
    assert_eq!(
        mine[0]["plan_change"],
        json!({ "from": "Equipe", "to": "Grátis" })
    );
    assert_eq!(mine[1]["action"], "platform.tenant_viewed");
    for item in &mine {
        assert_eq!(item["by"], "Dona do Moxeva");
        assert_eq!(item["person"], Value::Null);
        assert_eq!(item["tenant"]["name"], "Empresa de teste");
    }
}

#[tokio::test]
async fn auditoria_quebrada_nada_acontece() {
    let broken = prepared_pool(
        options(),
        2,
        "SET ROLE app_admin; SET search_path = sem_auditoria, public",
    );
    let app = TestApp::with(|state| state.admin = Some(broken)).await;
    app.db.break_audit().await;
    let (tenant, _) = app.founded().await;
    let office = Office::of(&app).await;
    let slug = &tenant.slug;
    for (method, rest, body) in [
        (Method::GET, "", None),
        (Method::PUT, "/plan", Some(json!({ "plan": "free" }))),
    ] {
        let path = format!("/tenants/{slug}{rest}");
        let reply = office.call(method, &path, body).await;
        assert_eq!(reply.problem(), (500, "internal-error"), "{path}");
        assert!(!reply.text.contains(slug));
    }
    let plan: String =
        sqlx::query_scalar("SELECT plan_key FROM subscriptions WHERE tenant_id = $1")
            .bind(tenant.id)
            .fetch_one(&app.db.admin)
            .await
            .unwrap();
    assert_eq!(plan, "team");
}
