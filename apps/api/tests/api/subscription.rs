//! Ver e trocar o plano.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;

use crate::{
    budgets::Desk,
    common::{TestTenant, app::Reply, app::TestApp, unaudited_pool, unique_email},
};

impl Desk {
    /// Empresa no Grátis, como nascem as de verdade.
    pub async fn free() -> Self {
        let desk = Self::new().await;
        desk.app.db.set_plan(&desk.tenant, "free").await;
        desk
    }

    pub async fn ask_plan(&self, plan: &str) -> Reply {
        let body = json!({ "plan": plan });
        self.call(Method::PUT, "/subscription", Some(body)).await
    }

    pub async fn choose(&self, plan: &str) -> Value {
        let reply = self.ask_plan(plan).await;
        assert_eq!(reply.status, StatusCode::OK, "{plan}: {:?}", reply.body);
        reply.body
    }

    pub async fn subscription(&self) -> Value {
        let reply = self.get("/subscription").await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        reply.body
    }

    /// Faz de conta que o dia da troca marcada chegou.
    pub async fn reach_next_month(&self) {
        let mut tx = self.app.db.as_owner(&self.tenant).await;
        let sql = "UPDATE subscriptions
                   SET next_plan_on = date_trunc('month', app_today()::timestamp)::date
                   WHERE next_plan_key IS NOT NULL";
        let done = sqlx::query(sql).execute(&mut *tx).await.unwrap();
        assert_eq!(done.rows_affected(), 1);
        tx.commit().await.unwrap();
    }

    async fn plan_events(&self) -> Vec<(String, Value)> {
        let events = self.app.db.events(self.tenant.id).await;
        events
            .into_iter()
            .filter(|(action, ..)| action.starts_with("subscription."))
            .map(|(action, _, changes)| (action, changes))
            .collect()
    }
}

async fn next_month(app: &TestApp) -> String {
    sqlx::query_scalar(
        "SELECT (date_trunc('month', app_today()::timestamp) + interval '1 month')::date::text",
    )
    .fetch_one(&app.db.app)
    .await
    .unwrap()
}

fn plan(subscription: &Value) -> &str {
    subscription["plan"]["key"].as_str().unwrap()
}

fn changes(from: &str, to: &str) -> Value {
    json!({ "plan": { "from": from, "to": to } })
}

#[tokio::test]
async fn os_planos_em_ordem() {
    let app = TestApp::new().await;
    let session = app.session_for(app.db.user().await).await;
    let reply = app.get("/v1/plans").session(&session).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.body,
        json!([
            {
                "key": "free", "name": "Grátis", "price_monthly": "0.00",
                "max_members": 2, "max_customers": 50, "max_proposals_month": 10,
            },
            {
                "key": "professional", "name": "Profissional", "price_monthly": "39.00",
                "max_members": 5, "max_customers": 1000, "max_proposals_month": 100,
            },
            {
                "key": "team", "name": "Equipe", "price_monthly": "99.00",
                "max_members": 20, "max_customers": 10000, "max_proposals_month": null,
            },
        ])
    );
}

#[tokio::test]
async fn todo_membro_ve_so_o_dono_troca() {
    let desk = Desk::free().await;
    desk.choose("professional").await;
    let seen = desk.subscription().await;
    for role in ["admin", "sales", "viewer"] {
        let person = desk.app.joins(&desk.tenant, role).await;
        let ask = async |method, rest: &str, body| {
            desk.call_as(&person.session, method, rest, body).await
        };
        let reply = ask(Method::GET, "/subscription", None).await;
        assert_eq!(reply.status, StatusCode::OK, "{role}");
        assert_eq!(reply.body["plan"], seen["plan"], "{role}");
        let body = Some(json!({ "plan": "team" }));
        for (method, rest, body) in [
            (Method::PUT, "/subscription", body),
            (Method::DELETE, "/subscription/next", None),
        ] {
            let reply = ask(method, rest, body).await;
            assert_eq!(reply.problem(), (403, "forbidden"), "{role} {rest}");
        }
    }
    assert_eq!(plan(&desk.subscription().await), "professional");
    let refused = desk.app.db.events(desk.tenant.id).await;
    let refused = refused
        .iter()
        .filter(|(action, ..)| action == "access.denied");
    assert!(refused.clone().count() >= 3);
    for (_, _, changes) in refused {
        assert_eq!(changes, &json!({ "permission": "billing.manage" }));
    }
}

#[tokio::test]
async fn subir_vale_na_hora() {
    let desk = Desk::free().await;
    let before = desk.subscription().await;
    assert_eq!((plan(&before), &before["next"]), ("free", &Value::Null));
    assert_eq!(before["next_month"], next_month(&desk.app).await);

    let reply = desk.choose("professional").await;
    assert_eq!(
        (plan(&reply), &reply["next"]),
        ("professional", &Value::Null)
    );
    assert_eq!(desk.subscription().await, reply);
    assert_eq!(
        desk.plan_events().await,
        [(
            "subscription.changed".into(),
            changes("free", "professional")
        )]
    );
    // Sobre a própria empresa.
    let last = desk.app.db.audited(desk.tenant.id).await.pop().unwrap();
    assert_eq!(last, ("tenant".to_owned(), desk.tenant.id.to_string()));
}

#[tokio::test]
async fn descer_vale_no_dia_1() {
    let desk = Desk::new().await;
    let on = next_month(&desk.app).await;
    let reply = desk.choose("free").await;
    assert_eq!(plan(&reply), "team");
    let next = json!({ "plan": "free", "name": "Grátis", "on": on });
    assert_eq!(reply["next"], next);
    assert_eq!(desk.subscription().await, reply);
    let mut scheduled = changes("team", "free");
    scheduled["on"] = json!(on);
    let events = [("subscription.change_scheduled".to_owned(), scheduled)];
    assert_eq!(desk.plan_events().await, events);
    // Repetir não muda nem registra nada.
    assert_eq!(desk.choose("free").await, reply);
    assert_eq!(desk.plan_events().await, events);

    desk.reach_next_month().await;
    let after = desk.subscription().await;
    assert_eq!((plan(&after), &after["next"]), ("free", &Value::Null));
    assert_eq!(desk.plan_events().await, events);
}

#[tokio::test]
async fn descer_nao_apaga_nada() {
    let desk = Desk::new().await;
    for role in ["admin", "sales"] {
        desk.app.joins(&desk.tenant, role).await;
    }
    desk.app.db.fill_customers(&desk.tenant, 59).await;
    desk.app.db.fill_proposals(&desk.tenant, 12, "now()").await;
    let before = desk.subscription().await;
    let usage = json!({ "members": 3, "customers": 60, "proposals": 12 });
    assert_eq!(before["usage"], usage);

    desk.choose("free").await;
    desk.reach_next_month().await;
    let after = desk.subscription().await;
    assert_eq!((plan(&after), &after["usage"]), ("free", &usage));
    for (rest, total) in [
        ("/members", 3),
        // O cliente dos orçamentos antigos está arquivado, e fora da lista de sempre.
        ("/customers", 60),
        ("/budgets", 12),
        ("/proposals", 12),
    ] {
        assert_eq!(desk.get(rest).await.body["total"], total, "{rest}");
    }
}

#[tokio::test]
async fn desistir_e_trocar_de_ideia() {
    let desk = Desk::new().await;
    let give_up = async || desk.delete("/subscription/next").await.status;
    // Sem troca marcada, nada acontece.
    assert_eq!(give_up().await, StatusCode::NO_CONTENT);
    desk.choose("team").await;
    assert_eq!(desk.plan_events().await, []);

    desk.choose("free").await;
    assert_eq!(give_up().await, StatusCode::NO_CONTENT);
    assert_eq!(desk.subscription().await["next"], Value::Null);
    // Outra troca para baixo toma o lugar da primeira.
    desk.choose("free").await;
    let reply = desk.choose("professional").await;
    assert_eq!(reply["next"]["plan"], "professional");
    // Pedir o plano atual também é desistir.
    let reply = desk.choose("team").await;
    assert_eq!((plan(&reply), &reply["next"]), ("team", &Value::Null));

    let events = desk.plan_events().await;
    let events: Vec<_> = events
        .iter()
        .map(|(action, changes)| (action.as_str(), changes["plan"]["to"].as_str().unwrap()))
        .collect();
    assert_eq!(
        events,
        [
            ("subscription.change_scheduled", "free"),
            ("subscription.change_canceled", "free"),
            ("subscription.change_scheduled", "free"),
            ("subscription.change_scheduled", "professional"),
            ("subscription.change_canceled", "professional"),
        ]
    );
}

#[tokio::test]
async fn subir_apaga_a_troca_marcada() {
    let desk = Desk::free().await;
    desk.choose("professional").await;
    desk.choose("free").await;
    let reply = desk.choose("team").await;
    assert_eq!((plan(&reply), &reply["next"]), ("team", &Value::Null));

    // Depois de vencida, a comparação é com o plano que vale: do Grátis, o Profissional é subir.
    desk.choose("free").await;
    desk.reach_next_month().await;
    let reply = desk.choose("professional").await;
    assert_eq!(
        (plan(&reply), &reply["next"]),
        ("professional", &Value::Null)
    );
    let last = desk.plan_events().await.pop().unwrap();
    assert_eq!(last.0, "subscription.changed");
    assert_eq!(last.1, changes("free", "professional"));

    // Descer com uma troca já vencida guarda o plano que vale, e não o antigo.
    desk.choose("team").await;
    desk.choose("professional").await;
    desk.reach_next_month().await;
    let reply = desk.choose("free").await;
    assert_eq!(plan(&reply), "professional");
    assert_eq!(reply["next"]["plan"], "free");
}

#[tokio::test]
async fn dois_donos_trocam_juntos() {
    let desk = Desk::free().await;
    let other = desk.app.joins(&desk.tenant, "owner").await;
    let ask = |session: &str, plan: &str| {
        let body = json!({ "plan": plan });
        let path = format!("/v1/t/{}/subscription", desk.tenant.slug);
        desk.app
            .call(Method::PUT, &path, Some(body))
            .session(session)
    };
    let gate = desk.app.db.lock_subscription(&desk.tenant).await;
    let (first, second) = desk
        .app
        .db
        .race(
            gate,
            async { ask(&desk.ana.session, "professional").await },
            async { ask(&other.session, "team").await },
        )
        .await;
    assert_eq!(
        (first.status, second.status),
        (StatusCode::OK, StatusCode::OK)
    );
    let now = desk.subscription().await;
    let events = desk.plan_events().await;
    let [(first, one), (second, two)] = events.as_slice() else {
        panic!("{events:?}")
    };
    assert_eq!(first, "subscription.changed");
    if one["plan"]["to"] == "professional" {
        // O segundo pedido viu o que o primeiro deixou.
        assert_eq!(two, &changes("professional", "team"));
        assert_eq!(now["next"], Value::Null);
    } else {
        assert_eq!(second, "subscription.change_scheduled");
        assert_eq!(two["plan"], changes("team", "professional")["plan"]);
        assert_eq!(now["next"]["plan"], "professional");
    }
    assert_eq!(plan(&now), "team");
}

#[tokio::test]
async fn plano_desconhecido() {
    let desk = Desk::free().await;
    for wanted in ["", "outro", "Free", "Grátis"] {
        let reply = desk.ask_plan(wanted).await;
        assert_eq!(reply.problem(), (422, "validation"), "{wanted}");
        assert_eq!(reply.field_errors()["plan"], "unknown", "{wanted}");
    }
    for body in [json!({}), json!({ "plan": "team", "price": "0.00" })] {
        let reply = desk.call(Method::PUT, "/subscription", Some(body)).await;
        assert_eq!(reply.problem(), (422, "validation"));
    }
    assert_eq!(plan(&desk.subscription().await), "free");
    assert_eq!(desk.plan_events().await, []);
}

/// Muda convites que já existem, o que a API não deixa fazer.
async fn age_invitation(app: &TestApp, tenant: &TestTenant, id: uuid::Uuid, change: &str) {
    let mut tx = app.db.as_owner(tenant).await;
    sqlx::query(AssertSqlSafe(format!(
        "UPDATE tenant_invitations SET {change} WHERE id = $1"
    )))
    .bind(id)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

#[tokio::test]
async fn uso_conta_certo() {
    let desk = Desk::new().await;
    let (app, tenant) = (&desk.app, &desk.tenant);
    // Outra empresa cheia, que não entra em nenhuma conta.
    let (other, _) = app.founded().await;
    app.db.fill_customers(&other, 5).await;
    app.db.fill_proposals(&other, 5, "now()").await;

    // Um convite que vale e três que não contam.
    for change in [
        None,
        Some("created_at = now() - interval '8 days', expires_at = now() - interval '1 day'"),
        Some("revoked_at = now()"),
        Some("accepted_at = now()"),
    ] {
        let email = unique_email("convite");
        let (id, _) = app.db.invite(tenant, desk.ana.user, &email, "viewer").await;
        if let Some(change) = change {
            age_invitation(app, tenant, id, change).await;
        }
    }
    let archived = desk
        .add("/customers", crate::customers::customer("Velho"))
        .await;
    let rest = format!("/customers/{}/archive", crate::budgets::id(&archived));
    desk.call(Method::POST, &rest, None).await;

    let month = "date_trunc('month', app_today()::timestamp)";
    let sao_paulo = |local: &str| format!("({local}) AT TIME ZONE 'America/Sao_Paulo'");
    // O último instante do mês passado e o primeiro deste.
    let before = sao_paulo(&format!("{month} - interval '1 microsecond'"));
    app.db.fill_proposals(tenant, 3, &before).await;
    app.db.fill_proposals(tenant, 2, &sao_paulo(month)).await;
    let usage = desk.subscription().await["usage"].clone();
    assert_eq!(
        usage,
        json!({ "members": 2, "customers": 1, "proposals": 2 })
    );

    // Rascunho não conta; enviada conta uma vez, mesmo cancelada e com outra versão.
    let budget = desk.offer("Reforma").await;
    let draft = desk.ready(&budget).await;
    let proposals = async || desk.subscription().await["usage"]["proposals"].clone();
    assert_eq!(proposals().await, 2);
    crate::proposal_changes::link_of(&desk.send(&draft).await);
    assert_eq!(proposals().await, 3);
    let (second, _) = desk.sent(&budget).await;
    assert_eq!(proposals().await, 3);
    let reply = desk.on(&second, "cancel", None).await;
    assert!(reply.status.is_success(), "{:?}", reply.body);
    assert_eq!(proposals().await, 3);
}

/// Sem o registro da auditoria, nada muda.
#[tokio::test]
async fn sem_auditoria_nada_troca() {
    let desk = Desk::free().await;
    desk.app.db.break_audit().await;
    let broken = TestApp::with(|state| state.db = unaudited_pool()).await;
    desk.choose("professional").await;
    desk.choose("free").await;
    let before = desk.subscription().await;
    let path = format!("/v1/t/{}/subscription", desk.tenant.slug);
    for (method, path, body) in [
        (Method::PUT, path.clone(), Some(json!({ "plan": "team" }))),
        (
            Method::PUT,
            path.clone(),
            Some(json!({ "plan": "professional" })),
        ),
        (Method::DELETE, format!("{path}/next"), None),
    ] {
        let reply = broken
            .call(method, &path, body)
            .session(&desk.ana.session)
            .await;
        assert_eq!(reply.problem(), (500, "internal-error"), "{path}");
    }
    assert_eq!(desk.subscription().await, before);
}
