//! Os limites do plano, como a API os faz valer.
use api::shared::token::Token;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{
    budgets::{Desk, id},
    common::{
        app::{PASSWORD, Person, Reply},
        unique_email,
    },
    customers::{customer, with},
};

const PLAN_LIMIT: (u16, &str) = (409, "plan-limit");
const NO_SEAT: (u16, &str) = (409, "no-seat");

impl Desk {
    async fn new_customer(&self) -> Reply {
        self.post("/customers", customer("Mais um")).await
    }

    async fn invites(&self, email: &str) -> Reply {
        let body = json!({ "email": email, "role": "viewer" });
        self.post("/invitations", body).await
    }

    /// Convite pronto, sem passar pelo limite, e a sessão de quem o recebeu.
    async fn invited(&self) -> (Token, String) {
        let (user, email) = self.app.db.person("Bia").await;
        let by = self.ana.user;
        let (_, token) = self.app.db.invite(&self.tenant, by, &email, "sales").await;
        (token, self.app.session_for(user).await)
    }

    async fn accepts(&self, (token, session): &(Token, String)) -> Reply {
        let body = json!({ "token": token.expose() });
        self.app
            .post("/v1/invitations/accept", body)
            .session(session)
            .await
    }

    async fn restores(&self, customer: &Value) -> Reply {
        let rest = format!("/customers/{}/restore", id(customer));
        self.call(Method::POST, &rest, None).await
    }

    async fn archived_customer(&self) -> Value {
        let customer = self.add("/customers", customer("Velho")).await;
        let rest = format!("/customers/{}/archive", id(&customer));
        let reply = self.call(Method::POST, &rest, None).await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
        customer
    }

    /// Orçamento com um rascunho de proposta pronto para enviar.
    async fn draft_to_send(&self) -> Value {
        self.ready(&self.offer("Reforma").await).await
    }

    async fn used(&self, resource: &str) -> i64 {
        self.subscription().await["usage"][resource]
            .as_i64()
            .unwrap()
    }

    /// A recusa diz o limite, o uso e o plano, e não deixa nada para trás.
    async fn refuses(&self, resource: &str, max: i64, asked: impl AsyncFn() -> Reply) {
        let before = (
            self.subscription().await,
            self.app.db.events(self.tenant.id).await,
        );
        let reply = asked().await;
        assert_eq!(reply.problem(), PLAN_LIMIT, "{resource}: {:?}", reply.body);
        let plan = &before.0["plan"]["name"];
        let used = &before.0["usage"][resource];
        assert_eq!(
            reply.body["limit"],
            json!({
                "resource": resource, "plan": plan, "max": max, "used": used,
                "largest": plan == "Equipe",
            })
        );
        let after = (
            self.subscription().await,
            self.app.db.events(self.tenant.id).await,
        );
        assert_eq!(after, before, "{resource}");
    }
}

/// Um passou e o outro não coube.
fn one_fits(first: &Reply, second: &Reply) {
    let (done, refused) = if first.status.is_success() {
        (first, second)
    } else {
        (second, first)
    };
    assert!(done.status.is_success(), "{:?}", done.body);
    assert_eq!(refused.problem(), PLAN_LIMIT, "{:?}", refused.body);
}

#[tokio::test]
async fn o_ultimo_cabe_o_seguinte_nao() {
    for (plan, [people, customers, proposals]) in
        [("free", [2, 50, 10]), ("professional", [5, 1000, 100])]
    {
        let desk = Desk::new().await;
        let (db, tenant) = (&desk.app.db, &desk.tenant);
        for _ in 2..people {
            desk.app.joins(tenant, "sales").await;
        }
        // A empresa já tem o cliente dos orçamentos.
        db.fill_customers(tenant, customers as i32 - 2).await;
        db.fill_proposals(tenant, proposals as i32 - 1, "now()")
            .await;
        db.set_plan(tenant, plan).await;

        let (last, extra) = (unique_email("ultima"), unique_email("extra"));
        let reply = desk.invites(&last).await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
        assert_eq!(desk.used("members").await, people);
        desk.refuses("members", people, async || desk.invites(&extra).await)
            .await;
        assert!(desk.app.mails(&extra).await.is_empty());

        // Arquivado, já não ocupa lugar.
        let archived = desk.archived_customer().await;
        let reply = desk.new_customer().await;
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
        assert_eq!(desk.used("customers").await, customers);
        desk.refuses("customers", customers, async || desk.new_customer().await)
            .await;
        desk.refuses("customers", customers, async || {
            desk.restores(&archived).await
        })
        .await;

        let [first, second] = [desk.draft_to_send().await, desk.draft_to_send().await];
        assert_eq!(desk.send(&first).await.status, StatusCode::OK);
        assert_eq!(desk.used("proposals").await, proposals);
        desk.refuses("proposals", proposals, async || desk.send(&second).await)
            .await;
        assert_eq!(desk.proposal(&second).await, second);
    }
}

#[tokio::test]
async fn equipe_nao_limita_propostas() {
    let desk = Desk::new().await;
    desk.app.db.fill_proposals(&desk.tenant, 100, "now()").await;
    let draft = desk.draft_to_send().await;
    assert_eq!(desk.send(&draft).await.status, StatusCode::OK);
    assert_eq!(desk.used("proposals").await, 101);
    // As pessoas, sim. E não há plano maior para sugerir.
    for _ in 1..20 {
        desk.app.joins(&desk.tenant, "viewer").await;
    }
    let email = unique_email("extra");
    desk.refuses("members", 20, async || desk.invites(&email).await)
        .await;
}

#[tokio::test]
async fn dois_pela_ultima_vaga() {
    let desk = Desk::free().await;
    let (db, tenant) = (&desk.app.db, &desk.tenant);
    let gate = async || db.lock_subscription(tenant).await;

    db.fill_customers(tenant, 48).await;
    let (a, b) = db
        .race(gate().await, desk.new_customer(), desk.new_customer())
        .await;
    one_fits(&a, &b);
    assert_eq!(desk.used("customers").await, 50);

    // Abre uma vaga e disputa de novo, agora com um que volta.
    let created = if a.status.is_success() { a } else { b };
    let rest = format!("/customers/{}/archive", id(&created.body));
    desk.call(Method::POST, &rest, None).await;
    let (a, b) = db
        .race(
            gate().await,
            desk.new_customer(),
            desk.restores(&created.body),
        )
        .await;
    one_fits(&a, &b);
    assert_eq!(desk.used("customers").await, 50);

    let emails = [unique_email("bia"), unique_email("caio")];
    let (a, b) = db
        .race(
            gate().await,
            desk.invites(&emails[0]),
            desk.invites(&emails[1]),
        )
        .await;
    one_fits(&a, &b);
    assert_eq!(desk.used("members").await, 2);

    db.fill_proposals(tenant, 9, "now()").await;
    let [first, second] = [desk.draft_to_send().await, desk.draft_to_send().await];
    let (a, b) = db
        .race(gate().await, desk.send(&first), desk.send(&second))
        .await;
    one_fits(&a, &b);
    assert_eq!(desk.used("proposals").await, 10);
}

/// Quem esperou a troca usa o limite novo, para mais ou para menos.
#[tokio::test]
async fn troca_de_plano_no_meio() {
    let desk = Desk::free().await;
    let (db, tenant) = (&desk.app.db, &desk.tenant);
    db.fill_customers(tenant, 49).await;
    for (plan, status) in [
        ("professional", StatusCode::CREATED),
        ("free", StatusCode::CONFLICT),
    ] {
        let mut gate = db.lock_subscription(tenant).await;
        sqlx::query("UPDATE subscriptions SET plan_key = $1")
            .bind(plan)
            .execute(&mut *gate)
            .await
            .unwrap();
        let release = async {
            db.wait_blocked(&mut gate, 1).await;
            gate.commit().await.unwrap();
        };
        let (reply, ()) = tokio::join!(desk.new_customer(), release);
        assert_eq!(reply.status, status, "{plan}: {:?}", reply.body);
    }
}

#[tokio::test]
async fn aceitar_sem_vaga() {
    let desk = Desk::free().await;
    let app = &desk.app;
    let person: Person = app.joins(&desk.tenant, "viewer").await;
    let bia = desk.invited().await;
    let email = unique_email("nova");
    let (_, new) = app
        .db
        .invite(&desk.tenant, desk.ana.user, &email, "viewer")
        .await;
    let signup = async || {
        let body = json!({ "token": new.expose(), "name": "Nova", "password": PASSWORD });
        app.post("/v1/invitations/signup", body).await
    };
    for reply in [desk.accepts(&bia).await, signup().await] {
        assert_eq!(reply.problem(), NO_SEAT, "{:?}", reply.body);
        // Nem o plano nem os números de uma empresa em que a pessoa não está.
        let mut keys: Vec<_> = reply.body.as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(keys, ["status", "title", "type"]);
        assert_eq!(reply.set_cookie(), None);
    }
    let accounts: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE email = $1::citext")
        .bind(&email)
        .fetch_one(&app.db.app)
        .await
        .unwrap();
    assert_eq!(accounts, 0);
    assert_eq!(app.db.open_invitations(&desk.tenant).await.len(), 2);
    assert_eq!(app.db.events(desk.tenant.id).await.len(), 1);

    // Abre uma vaga: o mesmo link serve. Depois, outro plano.
    let reply = desk.delete(&format!("/members/{}", person.member)).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    let reply = desk.accepts(&bia).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(signup().await.problem(), NO_SEAT);
    desk.choose("professional").await;
    let reply = signup().await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
}

/// O plano diminuiu e sobraram mais convites que vagas: entra quem aceitar primeiro.
#[tokio::test]
async fn mais_convites_que_vagas() {
    let desk = Desk::free().await;
    let [bia, caio] = [desk.invited().await, desk.invited().await];
    let db = &desk.app.db;
    let gate = db.lock_subscription(&desk.tenant).await;
    let (a, b) = db.race(gate, desk.accepts(&bia), desk.accepts(&caio)).await;
    let (done, refused) = if a.status.is_success() {
        (a, b)
    } else {
        (b, a)
    };
    assert_eq!(done.status, StatusCode::OK, "{:?}", done.body);
    assert_eq!(refused.problem(), NO_SEAT);
    assert_eq!(desk.get("/members").await.body["total"], 2);
}

#[tokio::test]
async fn convite_vencido_nao_ocupa() {
    let desk = Desk::free().await;
    let db = &desk.app.db;
    let old = desk.invites(&unique_email("vencido")).await;
    db.expire_invitations(&desk.tenant).await;
    let reply = desk.invites(&unique_email("bia")).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);

    let before = db.open_invitations(&desk.tenant).await;
    let rest = format!("/invitations/{}/resend", id(&old.body));
    desk.refuses("members", 2, async || {
        desk.call(Method::POST, &rest, None).await
    })
    .await;
    assert_eq!(db.open_invitations(&desk.tenant).await, before);
}

#[tokio::test]
async fn reenviar_no_limite_exato() {
    let desk = Desk::free().await;
    let app = &desk.app;
    let email = unique_email("bia");
    let invited = desk.invites(&email).await;
    let rest = format!("/invitations/{}/resend", id(&invited.body));
    let reply = desk.call(Method::POST, &rest, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    // Convidar o mesmo e-mail também é trocar o convite.
    let reply = desk.invites(&email).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    let link = app.last_link(&email).await;

    app.joins(&desk.tenant, "viewer").await;
    let before = app.db.open_invitations(&desk.tenant).await;
    let rest = format!("/invitations/{}/resend", id(&reply.body));
    let reply = desk.call(Method::POST, &rest, None).await;
    assert_eq!(reply.problem(), PLAN_LIMIT, "{:?}", reply.body);
    // Os outros já são 2: o convite trocado não entra nesta conta.
    assert_eq!(reply.body["limit"]["used"], 2);
    assert_eq!(app.db.open_invitations(&desk.tenant).await, before);
    assert_eq!(app.last_link(&email).await, link);
    let reply = app
        .post("/v1/invitations/inspect", json!({ "token": link }))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
}

#[tokio::test]
async fn versao_nova_nao_gasta() {
    let desk = Desk::free().await;
    let budget = desk.offer("Reforma").await;
    desk.sent(&budget).await;
    desk.app.db.fill_proposals(&desk.tenant, 9, "now()").await;
    let (second, _) = desk.sent(&budget).await;
    let reply = desk.on(&second, "cancel", None).await;
    assert!(reply.status.is_success(), "{:?}", reply.body);
    // Cancelar não devolve, e outra versão continua de graça.
    let draft = desk.draft_to_send().await;
    desk.refuses("proposals", 10, async || desk.send(&draft).await)
        .await;
    desk.sent(&budget).await;
    assert_eq!(desk.used("proposals").await, 10);
}

#[tokio::test]
async fn o_mes_e_o_de_sao_paulo() {
    let month = "date_trunc('month', app_today()::timestamp)";
    for (minute, status) in [
        ("- interval '1 minute'", StatusCode::OK),
        ("+ interval '0'", StatusCode::CONFLICT),
        // Em Londres, a noite do último dia já é o mês seguinte.
        (
            "+ interval '1 month' - interval '1 minute'",
            StatusCode::CONFLICT,
        ),
        // O primeiro instante do mês seguinte já é de outro mês.
        ("+ interval '1 month'", StatusCode::OK),
    ] {
        let desk = Desk::free().await;
        let at = format!("({month} {minute}) AT TIME ZONE 'America/Sao_Paulo'");
        desk.app.db.fill_proposals(&desk.tenant, 10, &at).await;
        let draft = desk.draft_to_send().await;
        let reply = desk.send(&draft).await;
        assert_eq!(reply.status, status, "{minute}: {:?}", reply.body);
    }
}

#[tokio::test]
async fn acima_do_limite_so_nao_acrescenta() {
    let desk = Desk::new().await;
    let (app, db) = (&desk.app, &desk.app.db);
    let bia = app.joins(&desk.tenant, "sales").await;
    let caio = app.joins(&desk.tenant, "viewer").await;
    let archived = desk.archived_customer().await;
    let extra = desk.add("/customers", customer("Sobra")).await;
    db.fill_customers(&desk.tenant, 58).await;
    let mut sent = Vec::new();
    for title in ["Link", "Cancelar", "Responder", "Cliente"] {
        sent.push(desk.sent(&desk.offer(title).await).await);
    }
    db.fill_proposals(&desk.tenant, 8, "now()").await;
    let draft = desk.draft_to_send().await;
    db.set_plan(&desk.tenant, "free").await;
    let usage = json!({ "members": 3, "customers": 60, "proposals": 12 });
    assert_eq!(desk.subscription().await["usage"], usage);

    // Os três acréscimos, não.
    let email = unique_email("extra");
    desk.refuses("members", 2, async || desk.invites(&email).await)
        .await;
    desk.refuses("customers", 50, async || desk.new_customer().await)
        .await;
    desk.refuses("customers", 50, async || desk.restores(&archived).await)
        .await;
    desk.refuses("proposals", 10, async || desk.send(&draft).await)
        .await;

    // Todo o resto, sim.
    let ok = async |method: Method, rest: String, body: Option<Value>| {
        let reply = desk.call(method.clone(), &rest, body).await;
        assert!(
            reply.status.is_success(),
            "{method} {rest}: {:?}",
            reply.body
        );
    };
    for rest in [
        "/customers",
        "/members",
        "/budgets",
        "/proposals",
        "/dashboard",
    ] {
        ok(Method::GET, rest.to_owned(), None).await;
        // Leitura não abre os membros, com ou sem limite.
        if rest != "/members" {
            let reply = desk.call_as(&caio.session, Method::GET, rest, None).await;
            assert_eq!(reply.status, StatusCode::OK, "{rest}");
        }
    }
    let one = format!("/customers/{}", id(&extra));
    let changed = with(customer("Sobra"), "phone", "(11) 3333-4444");
    let body = json!({ "revision": 1, "customer": changed });
    ok(Method::PUT, one.clone(), Some(body)).await;
    ok(Method::POST, format!("{one}/archive"), None).await;
    ok(Method::DELETE, one, None).await;
    let role = Some(json!({ "role": "viewer" }));
    ok(Method::PATCH, format!("/members/{}", bia.member), role).await;
    ok(Method::DELETE, format!("/members/{}", bia.member), None).await;
    ok(
        Method::POST,
        format!("/proposals/{}/link", id(&sent[0].0)),
        None,
    )
    .await;
    let reply = desk.on(&sent[1].0, "cancel", None).await;
    assert!(reply.status.is_success(), "{:?}", reply.body);
    let reply = desk.answers(&sent[2].0, "approved", None).await;
    assert!(reply.status.is_success(), "{:?}", reply.body);
    let answer = json!({
        "token": sent[3].1.expose(), "decision": "approved", "name": "Cliente", "note": null,
    });
    let reply = app.post("/v1/public/proposals/answer", answer).await;
    assert!(reply.status.is_success(), "{:?}", reply.body);
    // Um orçamento novo também: só o envio gasta.
    ok(Method::DELETE, format!("/proposals/{}", id(&draft)), None).await;
    desk.budget("Outro").await;
}

#[tokio::test]
async fn voltar_ao_limite() {
    let desk = Desk::new().await;
    desk.app.db.fill_customers(&desk.tenant, 49).await;
    let extra = desk.add("/customers", customer("Sobra")).await;
    desk.app.db.set_plan(&desk.tenant, "free").await;
    // Com 51, arquivar um ainda não abre vaga.
    let archive = async |customer: &Value| {
        let rest = format!("/customers/{}/archive", id(customer));
        desk.call(Method::POST, &rest, None).await
    };
    assert_eq!(archive(&extra).await.status, StatusCode::NO_CONTENT);
    desk.refuses("customers", 50, async || desk.new_customer().await)
        .await;
    assert_eq!(archive(&desk.customer).await.status, StatusCode::NO_CONTENT);
    assert_eq!(desk.new_customer().await.status, StatusCode::CREATED);
    desk.refuses("customers", 50, async || desk.new_customer().await)
        .await;
}

#[tokio::test]
async fn desarquivar_o_que_nao_esta() {
    let desk = Desk::free().await;
    desk.app.db.fill_customers(&desk.tenant, 49).await;
    let reply = desk.restores(&desk.customer).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
}
