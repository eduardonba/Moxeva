//! Empresa suspensa pela administração do Moxeva: lê e baixa, mas não muda nada.
use api::shared::token::Token;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    access::{concrete, tenant_routes},
    budgets::{Desk, hold, id},
    common::{
        MATRIX, TestTenant,
        app::{PASSWORD, Reply, TestApp},
        options, prepared_pool, unique_email,
    },
    customers::customer,
    invitation_accept::{accept, count_accounts, inspect, signup},
    platform_tenants::{Office, left_for},
    proposal_link::{approve, logo, on, open, pdf, signed, viewed},
    tenant_logo::BLUE,
};

const SUSPENDED: (u16, &str) = (403, "tenant-suspended");
const UNAVAILABLE: (u16, &str) = (409, "tenant-unavailable");
const GONE: (u16, &str) = (404, "invalid-link");

impl Office<'_> {
    async fn ask_suspension(&self, tenant: &TestTenant, reason: &str) -> Reply {
        let rest = format!("/tenants/{}/suspension", tenant.slug);
        self.call(Method::PUT, &rest, Some(json!({ "reason": reason })))
            .await
    }

    async fn suspend(&self, tenant: &TestTenant, reason: &str) {
        let reply = self.ask_suspension(tenant, reason).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    }

    async fn reactivate(&self, tenant: &TestTenant) {
        let rest = format!("/tenants/{}/suspension", tenant.slug);
        let reply = self.call(Method::DELETE, &rest, None).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    }
}

/// Percorre o contrato: uma rota nova que mude algo entra aqui sozinha.
#[tokio::test]
async fn suspensa_nao_muda_nada_por_rota_nenhuma() {
    let app = TestApp::new().await;
    let (session, tenant) = app.member("owner").await;
    app.db.suspend(tenant.id, "abuse").await;
    let before = app.db.events(tenant.id).await;
    let mut allowed = Vec::new();
    let mut refused = 0;
    for (method, path, _) in tenant_routes() {
        if method == Method::GET {
            continue;
        }
        if path.ends_with("/leave") {
            allowed.push(path);
            continue;
        }
        let reply = app
            .call(method.clone(), &concrete(&path, &tenant.slug), None)
            .session(&session)
            .await;
        assert_eq!(reply.problem(), SUSPENDED, "{method} {path}");
        refused += 1;
    }
    assert_eq!(allowed, ["/v1/t/{slug}/leave"]);
    assert!(refused >= 35, "{refused}");
    // Não é tentativa de abuso: não vai para a auditoria.
    assert_eq!(app.db.events(tenant.id).await, before);

    // Os mesmos pedidos com um corpo que passaria, e o que está gravado fica como estava.
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let draft = desk.ready(&budget).await;
    let rest = format!("/customers/{}", id(&desk.customer));
    let copy = desk.get(&rest).await.body;
    desk.app.db.suspend(desk.tenant.id, "abuse").await;
    for reply in [
        desk.post("/customers", customer("Novo")).await,
        desk.post("/budgets", desk.heading("Novo")).await,
        desk.send(&draft).await,
        desk.act(&budget, "archive").await,
        desk.delete(&format!("/budgets/{}", id(&budget))).await,
        desk.ask_plan("free").await,
        desk.call(Method::PATCH, "", Some(json!({ "name": "Outro nome" })))
            .await,
    ] {
        assert_eq!(reply.problem(), SUSPENDED);
    }
    assert_eq!(desk.get(&rest).await.body, copy);
    assert_eq!(desk.proposal(&draft).await["state"], "draft");
}

/// Falta de permissão continua sendo recusa de permissão, e registrada.
#[tokio::test]
async fn permissao_vem_antes_da_suspensao() {
    let app = TestApp::new().await;
    let (session, tenant) = app.member("viewer").await;
    app.db.suspend(tenant.id, "abuse").await;
    let reply = app
        .post(
            &format!("/v1/t/{}/customers", tenant.slug),
            customer("Novo"),
        )
        .session(&session)
        .await;
    assert_eq!(reply.problem(), (403, "forbidden"));
}

#[tokio::test]
async fn suspensa_continua_lendo() {
    let desk = Desk::new().await;
    desk.paint_logo(BLUE).await;
    let item = desk.catalog("10.00").await;
    let budget = desk.offer("Reforma").await;
    let (proposal, _) = desk.sent(&budget).await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let mut routes = Vec::new();
    for (method, path, access) in tenant_routes() {
        if method != Method::GET {
            continue;
        }
        let record = [
            ("/customers/", &desk.customer),
            ("/catalog/", &item),
            ("/budgets/", &budget),
            ("/proposals/", &proposal),
        ]
        .into_iter()
        .find(|(part, _)| path.contains(part));
        let path = path.replace("{slug}", &tenant.slug);
        let path = match record {
            Some((_, record)) => path.replace("{id}", id(record)),
            None => path,
        };
        assert!(!path.contains('{'), "{path}");
        routes.push((path, access));
    }
    assert!(routes.len() >= 20, "{}", routes.len());
    let mut people = Vec::new();
    for (role, granted) in MATRIX {
        people.push((app.joins(tenant, role).await.session, granted));
    }
    let read = async || {
        let mut seen = Vec::new();
        for (session, granted) in &people {
            for (path, access) in &routes {
                let reply = app.get(path).session(session).await;
                let allowed = access == "member" || granted.contains(&access.as_str());
                let expected = if allowed { 200 } else { 403 };
                assert_eq!(reply.status.as_u16(), expected, "{path}: {:?}", reply.body);
                // A empresa em si diz que está suspensa, e a auditoria e o PDF mudam com a hora.
                let same = path.matches('/').count() > 3
                    && !path.ends_with("/audit")
                    && !path.ends_with("/pdf");
                seen.push((path.clone(), same.then_some(reply.text)));
            }
        }
        seen
    };
    let before = read().await;
    app.db.suspend(tenant.id, "abuse").await;
    assert_eq!(read().await, before);
}

#[tokio::test]
async fn quem_nao_participa_continua_sem_saber() {
    let app = TestApp::new().await;
    let (session, _) = app.member("owner").await;
    let (_, other) = app.member("owner").await;
    app.db.suspend(other.id, "abuse").await;
    for (method, path, _) in tenant_routes() {
        let reply = app
            .call(method.clone(), &concrete(&path, &other.slug), None)
            .session(&session)
            .await;
        assert_eq!(reply.problem(), (404, "not-found"), "{method} {path}");
    }
}

/// A suspensão chega entre a conferência da API e a gravação: quem recusa é o banco.
#[tokio::test]
async fn pedido_no_meio_do_caminho() {
    let desk = Desk::new().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let budget = desk.offer("Reforma").await;
    let (proposal, token) = desk.sent(&budget).await;
    let (bia, email) = app.db.person("Bia").await;
    let (_, invitation) = app.db.invite(tenant, desk.ana.user, &email, "sales").await;
    let session = app.session_for(bia).await;
    let count = async || desk.get("/customers").await.body["total"].clone();
    let before = (count().await, app.db.events(tenant.id).await);

    // O cadastro para na assinatura; o cliente, na proposta; o convite, na empresa.
    let mut gate = app.db.lock_subscription(tenant).await;
    let suspend = async {
        app.db.wait_blocked(&mut gate, 1).await;
        app.db.suspend(tenant.id, "abuse").await;
        gate.commit().await.unwrap();
    };
    let (reply, ()) = tokio::join!(desk.post("/customers", customer("Novo")), suspend);
    assert_eq!(reply.problem(), SUSPENDED);
    app.db.reactivate(tenant.id).await;

    const ROW: &str = "SELECT 1 FROM proposals WHERE id = $1 FOR UPDATE";
    for action in ["answer", "viewed"] {
        let mut gate = app.db.as_owner(tenant).await;
        hold(&mut gate, ROW, &proposal).await;
        let suspend = async {
            app.db.wait_blocked(&mut gate, 1).await;
            app.db.suspend(tenant.id, "abuse").await;
            gate.commit().await.unwrap();
        };
        let body = match action {
            "answer" => signed(&token, "approved", "Maria", None),
            _ => json!({ "token": token.expose() }),
        };
        let (reply, ()) = tokio::join!(on(&desk, action, body), suspend);
        assert_eq!(reply.problem(), GONE, "{action}");
        app.db.reactivate(tenant.id).await;
    }

    let mut gate = app.db.lock_tenant(tenant).await;
    let suspend = async {
        app.db.wait_blocked(&mut gate, 1).await;
        app.db.suspend(tenant.id, "abuse").await;
        gate.commit().await.unwrap();
    };
    let (reply, ()) = tokio::join!(accept(app, &session, invitation.expose()), suspend);
    assert_eq!(reply.problem(), UNAVAILABLE);
    app.db.reactivate(tenant.id).await;

    // Nada foi gravado, nem na auditoria.
    assert_eq!((count().await, app.db.events(tenant.id).await), before);
    let seen = desk.proposal(&proposal).await;
    assert_eq!(seen["state"], "sent");
    assert_eq!(app.db.membership(tenant, bia).await, None);
    // E tudo o que foi recusado funciona agora.
    assert_eq!(approve(&desk, &token).await.status, StatusCode::OK);
    let reply = accept(app, &session, invitation.expose()).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
}

#[tokio::test]
async fn links_param_e_voltam() {
    let desk = Desk::new().await;
    desk.paint_logo(BLUE).await;
    let budget = desk.offer("Reforma").await;
    let (proposal, token) = desk.sent(&budget).await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let office = Office::of(app).await;
    let opened = open(&desk, &token).await;
    assert_eq!(opened.status, StatusCode::OK);

    office.suspend(tenant, "abuse").await;
    let invented = Token::generate().unwrap();
    for (action, body) in [
        ("open", json!({ "token": token.expose() })),
        ("viewed", json!({ "token": token.expose() })),
        ("answer", signed(&token, "approved", "Maria", None)),
        ("answer", signed(&token, "rejected", "Maria", Some("Caro"))),
        ("pdf", json!({ "token": token.expose() })),
        ("logo", json!({ "token": token.expose() })),
    ] {
        let reply = on(&desk, action, body.clone()).await;
        assert_eq!(reply.problem(), GONE, "{action}");
        // Igual a um link que nunca existiu, também para quem é da empresa.
        let mut other = body.clone();
        other["token"] = json!(invented.expose());
        let missing = on(&desk, action, other).await;
        assert_eq!(reply.fingerprint(), missing.fingerprint(), "{action}");
        let member = on(&desk, action, body).session(&desk.ana.session).await;
        assert_eq!(member.fingerprint(), missing.fingerprint(), "{action}");
    }
    // Para a empresa, a proposta não mudou.
    let mut seen = desk.proposal(&proposal).await;
    assert_eq!(seen["state"], "sent");
    seen["events"] = proposal["events"].clone();
    assert_eq!(seen, proposal);

    office.reactivate(tenant).await;
    assert_eq!(open(&desk, &token).await.body, opened.body);
    assert_eq!(viewed(&desk, &token).await.status, StatusCode::NO_CONTENT);
    assert_eq!(pdf(&desk, &token).await.status, StatusCode::OK);
    assert_eq!(logo(&desk, &token).await.status, StatusCode::OK);
    assert_eq!(approve(&desk, &token).await.status, StatusCode::OK);
}

#[tokio::test]
async fn convite_espera() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (bia, email) = app.db.person("Bia").await;
    let new = unique_email("nova");
    let (_, for_bia) = app.db.invite(&tenant, owner.user, &email, "sales").await;
    let (_, for_new) = app.db.invite(&tenant, owner.user, &new, "viewer").await;
    let session = app.session_for(bia).await;
    app.db.suspend(tenant.id, "abuse").await;
    // Abrir o convite não diz nada da suspensão.
    let reply = inspect(&app, for_bia.expose()).await;
    assert_eq!(reply.status, StatusCode::OK);
    for _ in 0..2 {
        let reply = accept(&app, &session, for_bia.expose()).await;
        assert_eq!(reply.problem(), UNAVAILABLE);
        assert!(reply.set_cookie().is_none());
        let reply = signup(&app, for_new.expose(), PASSWORD).await;
        assert_eq!(reply.problem(), UNAVAILABLE);
        assert!(reply.set_cookie().is_none());
    }
    // Nenhuma conta pela metade, e a sessão aberta continua a mesma.
    assert_eq!(count_accounts(&app, &new).await, 0);
    assert_eq!(app.get("/v1/me").session(&session).await.status, 200);
    app.db.reactivate(tenant.id).await;
    let reply = accept(&app, &session, for_bia.expose()).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let reply = signup(&app, for_new.expose(), PASSWORD).await;
    assert!(reply.status.is_success(), "{:?}", reply.body);
}

#[tokio::test]
async fn sair_da_empresa() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let bia = app.joins(&tenant, "admin").await;
    // Os convites que ela enviou são cancelados junto.
    app.db
        .invite(&tenant, bia.user, &unique_email("convidada"), "viewer")
        .await;
    app.db.suspend(tenant.id, "abuse").await;
    let path = format!("/v1/t/{}/leave", tenant.slug);
    let reply = app.post(&path, json!({})).session(&bia.session).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(app.db.membership(&tenant, bia.user).await, None);
    assert!(app.db.open_invitations(&tenant).await.is_empty());
    let events = app.db.events(tenant.id).await;
    let (action, actor, _) = events.last().unwrap();
    assert_eq!((action.as_str(), *actor), ("member.left", Some(bia.user)));
    // O último Dono continua não podendo.
    let reply = app.post(&path, json!({})).session(&owner.session).await;
    assert_eq!(reply.problem(), (409, "last-owner"));
}

#[tokio::test]
async fn suspensao_nao_vaza_para_outra_empresa() {
    let desk = Desk::new().await;
    let (app, normal) = (&desk.app, &desk.tenant);
    let suspended = app.db.tenant(desk.ana.user).await;
    let office = Office::of(app).await;
    office.suspend(&suspended, "abuse").await;
    let details = async |tenant: &TestTenant| {
        let reply = app
            .get(&format!("/v1/t/{}", tenant.slug))
            .session(&desk.ana.session)
            .await;
        reply.body["suspension"].clone()
    };
    let me = app.get("/v1/me").session(&desk.ana.session).await;
    for item in me.body["tenants"].as_array().unwrap() {
        let expected = item["slug"] == suspended.slug.as_str();
        assert_eq!(item["suspended"], expected, "{item}");
    }
    assert_eq!(details(normal).await, Value::Null);
    assert_eq!(details(&suspended).await["reason"], "abuse");
    assert_eq!(office.open(normal).await["suspension"], Value::Null);
    let reply = desk.post("/customers", customer("Novo")).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    assert_eq!(left_for(app, normal).await, []);
}

/// `tenant_blocks_mine` mostra as suspensões de todas as empresas da pessoa, e o gatilho pergunta
/// só se vê alguma. Os contextos não se misturam: nada disso pode travar o resto da vida dela.
#[tokio::test]
async fn quem_tambem_esta_numa_suspensa_segue_na_outra() {
    let desk = Desk::new().await;
    let (app, normal, ana) = (&desk.app, &desk.tenant, &desk.ana);
    // Dona de uma suspensa e vendedora em outra, também suspensa.
    let own = app.db.tenant(ana.user).await;
    let (theirs, _) = app.founded().await;
    app.db.join(&theirs, ana.user, "sales").await;
    app.db.suspend(own.id, "abuse").await;
    app.db.suspend(theirs.id, "court_order").await;

    // Grava na normal, em cada tabela que tem o gatilho.
    desk.paint_logo(BLUE).await;
    desk.catalog("10.00").await;
    let contact = json!({ "name": "Rui", "role": null, "email": null, "phone": null });
    let rest = format!("/customers/{}/contacts", id(&desk.customer));
    let reply = desk.post(&rest, contact).await;
    assert!(reply.status.is_success(), "{:?}", reply.body);
    let budget = desk.offer("Reforma").await;
    let (_, token) = desk.sent(&budget).await;
    assert_eq!(approve(&desk, &token).await.status, StatusCode::OK);
    let reply = desk
        .call(Method::PATCH, "", Some(json!({ "name": "Nome novo" })))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    desk.choose("free").await;
    app.joins(normal, "sales").await;
    let email = unique_email("convidada");
    // No plano que ainda vale há lugar para o convite.
    let body = json!({ "email": email, "role": "viewer" });
    let reply = desk.post("/invitations", body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);

    // Aceita o convite de uma terceira.
    let (third, owner) = app.founded().await;
    let (_, invitation) = app.db.invite(&third, owner.user, &ana.email, "sales").await;
    let reply = accept(app, &ana.session, invitation.expose()).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let session = reply.session();

    // E cria uma empresa nova, em que também grava.
    let reply = app
        .post("/v1/tenants", json!({ "name": "Empresa nova" }))
        .session(&session)
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    let session = reply.session();
    let slug = reply.body["slug"].as_str().unwrap();
    let reply = app
        .post(&format!("/v1/t/{slug}/customers"), customer("Primeiro"))
        .session(&session)
        .await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);

    // As duas suspensas continuam suspensas.
    for tenant in [&own, &theirs] {
        let path = format!("/v1/t/{}/customers", tenant.slug);
        let reply = app.post(&path, customer("Novo")).session(&session).await;
        assert_eq!(reply.problem(), SUSPENDED);
    }
}

#[tokio::test]
async fn detalhes_da_empresa_suspensa() {
    let app = TestApp::new().await;
    let (tenant, _) = app.founded().await;
    let office = Office::of(&app).await;
    let mut people = Vec::new();
    for (role, granted) in MATRIX {
        people.push((app.joins(&tenant, role).await.session, granted));
    }
    let details = async |session: &str| {
        let path = format!("/v1/t/{}", tenant.slug);
        app.get(&path).session(session).await.body
    };
    office.suspend(&tenant, "security").await;
    for (session, granted) in &people {
        let seen = details(session).await;
        assert_eq!(seen["suspension"]["reason"], "security");
        let kept: Vec<_> = granted
            .iter()
            .filter(|key| ["members.read", "audit.read", "tenant.update"].contains(*key))
            .collect();
        let mut permissions: Vec<_> = seen["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|key| key.as_str().unwrap())
            .collect();
        permissions.sort_unstable();
        let mut kept: Vec<_> = kept.into_iter().copied().collect();
        kept.sort_unstable();
        assert_eq!(permissions, kept);
    }
    office.reactivate(&tenant).await;
    for (session, granted) in &people {
        let seen = details(session).await;
        assert_eq!(seen["suspension"], Value::Null);
        assert_eq!(seen["permissions"].as_array().unwrap().len(), granted.len());
    }
}

#[tokio::test]
async fn suspender_trocar_o_motivo_e_reativar() {
    let app = TestApp::new().await;
    let (tenant, _) = app.founded().await;
    let office = Office::of(&app).await;
    let state = async || {
        office.get(&format!("/tenants?q={}", tenant.slug)).await["items"][0]["suspension"].clone()
    };
    // Reativar uma ativa não muda nem registra.
    office.reactivate(&tenant).await;
    office.suspend(&tenant, "abuse").await;
    let since = state().await["since"].clone();
    office.suspend(&tenant, "abuse").await;
    office.suspend(&tenant, "other").await;
    // A data é a da suspensão, e não a do motivo.
    assert_eq!(state().await, json!({ "since": since, "reason": "other" }));
    office.reactivate(&tenant).await;
    office.reactivate(&tenant).await;
    assert_eq!(state().await, Value::Null);

    let suspended = "platform.tenant_suspended";
    let reactivated = "platform.tenant_reactivated";
    let log: Vec<_> = office
        .log()
        .await
        .into_iter()
        .map(|(action, entity, changes)| {
            assert_eq!(entity, Some(tenant.id));
            (action, changes)
        })
        .collect();
    assert_eq!(
        log,
        [
            (suspended.to_owned(), json!({ "reason": "abuse" })),
            (
                suspended.to_owned(),
                json!({ "reason": { "from": "abuse", "to": "other" } })
            ),
            (reactivated.to_owned(), Value::Null),
        ]
    );
    assert_eq!(
        left_for(&app, &tenant).await,
        [
            (suspended.to_owned(), None, json!({ "reason": "abuse" })),
            (
                suspended.to_owned(),
                None,
                json!({ "reason": "other", "changed": true })
            ),
            (reactivated.to_owned(), None, Value::Null),
        ]
    );

    for reason in ["Abuse", "", "motivo"] {
        let reply = office.ask_suspension(&tenant, reason).await;
        assert_eq!(reply.problem(), (422, "validation"));
        assert_eq!(reply.field_errors()["reason"], "unknown");
    }
    for slug in ["nao-existe", "%00"] {
        for method in [Method::PUT, Method::DELETE] {
            let reply = office
                .call(
                    method,
                    &format!("/tenants/{slug}/suspension"),
                    Some(json!({ "reason": "abuse" })),
                )
                .await;
            assert_eq!(reply.problem(), (404, "not-found"));
        }
    }
    // O plano de uma suspensa ainda pode mudar por aqui.
    office.suspend(&tenant, "abuse").await;
    let reply = office.ask_plan(&tenant, "free").await;
    assert_eq!(reply.body["plan"]["key"], "free");
    assert_eq!(reply.body["suspension"]["reason"], "abuse");
}

/// Duas pessoas ao mesmo tempo: uma suspende, a outra só acha feito.
#[tokio::test]
async fn suspender_ao_mesmo_tempo() {
    let app = TestApp::new().await;
    let (tenant, _) = app.founded().await;
    let [one, two] = [Office::of(&app).await, Office::of(&app).await];
    let gate = app.db.lock_subscription(&tenant).await;
    let (first, second) = app
        .db
        .race(
            gate,
            one.ask_suspension(&tenant, "abuse"),
            two.ask_suspension(&tenant, "abuse"),
        )
        .await;
    assert_eq!(
        (first.status, second.status),
        (StatusCode::NO_CONTENT, StatusCode::NO_CONTENT)
    );
    assert_eq!(left_for(&app, &tenant).await.len(), 1);
    assert_eq!(one.log().await.len() + two.log().await.len(), 1);
}

#[tokio::test]
async fn pedido_judicial_nao_e_mostrado() {
    let desk = Desk::new().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    let office = Office::of(app).await;
    office.suspend(tenant, "abuse").await;
    office.suspend(tenant, "court_order").await;
    let details = desk.get("").await;
    assert_eq!(details.body["suspension"]["reason"], Value::Null);
    assert!(details.body["suspension"]["since"].is_string());
    let audit = desk.get("/audit").await;
    let item = &audit.body["items"][0];
    assert_eq!(item["action"], "platform.tenant_suspended");
    assert_eq!(item["by"], Value::Null);
    assert_eq!(item["details"]["suspension_reason"], Value::Null);
    // Mudar o motivo não é suspender de novo, e a trilha diz qual dos dois foi.
    assert_eq!(item["details"]["reason_changed"], true);
    assert_eq!(audit.body["items"][1]["details"]["reason_changed"], false);
    assert_eq!(
        audit.body["items"][1]["details"]["suspension_reason"],
        "abuse"
    );
    for reply in [&details, &audit] {
        assert!(!reply.text.contains("court"), "{}", reply.text);
    }
    assert_eq!(left_for(app, tenant).await[1].2, json!({ "changed": true }));
    // A administração guarda e vê.
    assert_eq!(
        office.log().await[1].2,
        json!({ "reason": { "from": "abuse", "to": "court_order" } })
    );
    assert_eq!(
        office.open(tenant).await["suspension"]["reason"],
        "court_order"
    );
    let log = office.get("/audit").await;
    let entry = log["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| {
            item["tenant"]["slug"] == tenant.slug.as_str() && item["reason"] == "court_order"
        })
        .unwrap();
    assert_eq!(entry["previous_reason"], "abuse");
}

#[tokio::test]
async fn sem_auditoria_nem_suspende_nem_reativa() {
    let broken = prepared_pool(
        options(),
        2,
        "SET ROLE app_admin; SET search_path = sem_auditoria, public",
    );
    let app = TestApp::with(|state| state.admin = Some(broken)).await;
    app.db.break_audit().await;
    let (tenant, _) = app.founded().await;
    let office = Office::of(&app).await;
    let blocked = async || {
        sqlx::query_scalar::<_, String>("SELECT reason FROM tenant_blocks WHERE tenant_id = $1")
            .bind(tenant.id)
            .fetch_optional(&app.db.admin)
            .await
            .unwrap()
    };
    let reply = office.ask_suspension(&tenant, "abuse").await;
    assert_eq!(reply.problem(), (500, "internal-error"));
    assert_eq!(blocked().await, None);
    app.db.suspend(tenant.id, "abuse").await;
    let reply = office.ask_suspension(&tenant, "other").await;
    assert_eq!(reply.problem(), (500, "internal-error"));
    let rest = format!("/tenants/{}/suspension", tenant.slug);
    let reply = office.call(Method::DELETE, &rest, None).await;
    assert_eq!(reply.problem(), (500, "internal-error"));
    assert_eq!(blocked().await.as_deref(), Some("abuse"));
}
