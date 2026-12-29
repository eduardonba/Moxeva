//! Regras garantidas pelo próprio banco para propostas, eventos e o link do cliente.
use api::{
    modules::{
        proposals::{Decision, ProposalState},
        tenants::{ProposalLinkTx, Trace},
    },
    shared::token::Token,
};
use sqlx::{AssertSqlSafe, PgConnection};
use time::{OffsetDateTime, macros::datetime};
use uuid::Uuid;

use crate::common::{TestDb, TestTenant, sqlstate};

const DENIED: Option<&str> = Some("42501");
const CHECK: Option<&str> = Some("23514");
const REPEATED: Option<&str> = Some("23505");
const UNKNOWN: Option<&str> = Some("23503");
/// O gatilho recusou.
const GUARD: Option<&str> = Some("P0001");

/// Como uma proposta pode estar. `late` está gravada como enviada, mas já venceu.
const SENT_STATES: [&str; 6] = [
    "sent", "late", "approved", "rejected", "expired", "canceled",
];

const TRACE: Trace = Trace {
    ip_hash: [7; 32],
    user_agent: None,
};

/// Empresa com um orçamento, sem passar pela API.
struct Shop {
    db: TestDb,
    tenant: TestTenant,
    ana: Uuid,
    budget: Uuid,
}

impl Shop {
    async fn new() -> Self {
        let db = TestDb::new().await;
        let ana = db.user().await;
        let tenant = db.tenant(ana).await;
        let mut shop = Self {
            db,
            tenant,
            ana,
            budget: Uuid::nil(),
        };
        shop.budget = shop.new_budget(1).await;
        shop
    }

    async fn new_budget(&self, number: i32) -> Uuid {
        let (customer, budget) = (Uuid::now_v7(), Uuid::now_v7());
        let mut tx = self.db.context(Some(self.tenant.id), None).await;
        sqlx::query(
            "INSERT INTO customers (id, tenant_id, kind, name, search_text)
             VALUES ($1, $2, 'person', 'Cliente', 'cliente')",
        )
        .bind(customer)
        .bind(self.tenant.id)
        .execute(&mut *tx)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO budgets (id, tenant_id, number, customer_id, title, search_text)
             VALUES ($1, $2, $3, $4, 'Título', 'titulo')",
        )
        .bind(budget)
        .bind(self.tenant.id)
        .bind(number)
        .bind(customer)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
        budget
    }

    /// Proposta já nesta situação, com o link dela. Só a dona das tabelas consegue criá-la assim.
    async fn proposal(&self, version: i16, state: &str) -> (Uuid, Token) {
        self.try_proposal(self.budget, version, state, &[])
            .await
            .unwrap()
    }

    /// Com algumas colunas trocadas por estas expressões.
    async fn try_proposal(
        &self,
        budget: Uuid,
        version: i16,
        state: &str,
        changes: &[(&str, &str)],
    ) -> Result<(Uuid, Token), sqlx::Error> {
        let (id, token) = (Uuid::now_v7(), Token::generate().unwrap());
        let status = if matches!(state, "late" | "viewed") {
            "sent"
        } else {
            state
        };
        let was_sent = state != "draft";
        let linked = was_sent && state != "canceled";
        let past = matches!(state, "late" | "expired");
        let or_null = |keep: bool, value: &str| if keep { value } else { "NULL" }.to_owned();
        let mut columns = vec![
            ("id", format!("'{id}'")),
            ("tenant_id", format!("'{}'", self.tenant.id)),
            ("budget_id", format!("'{budget}'")),
            ("version", version.to_string()),
            ("status", format!("'{status}'")),
            ("title", "'Título'".to_owned()),
            (
                "valid_until",
                format!("app_today() + {}", if past { -1 } else { 10 }),
            ),
            (
                "document",
                or_null(
                    was_sent,
                    r#"'{"number": 1, "company": {"name": "Empresa de teste"}}'"#,
                ),
            ),
            ("total", or_null(was_sent, "10")),
            ("link_id", or_null(linked, "gen_random_uuid()")),
            (
                "link_hash",
                or_null(linked, &format!("sha256('{}')", token.expose())),
            ),
            ("sent_at", or_null(was_sent, "now()")),
            ("first_viewed_at", or_null(state == "viewed", "now()")),
            ("last_viewed_at", or_null(state == "viewed", "now()")),
            (
                "closed_at",
                or_null(!matches!(status, "draft" | "sent"), "now()"),
            ),
            ("created_by", format!("'{}'", self.ana)),
            ("sent_by", or_null(was_sent, &format!("'{}'", self.ana))),
        ];
        for (name, value) in changes {
            columns.retain(|(column, _)| column != name);
            columns.push((name, (*value).to_owned()));
        }
        let (names, values): (Vec<_>, Vec<_>) = columns.into_iter().unzip();
        let sql = format!(
            "INSERT INTO proposals ({}) VALUES ({})",
            names.join(", "),
            values.join(", ")
        );
        let mut tx = self.db.as_owner(&self.tenant).await;
        sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok((id, token))
    }

    /// O que o banco responde a este comando no contexto da empresa: linhas ou erro. Desfaz.
    async fn company(&self, sql: &str) -> Result<u64, Option<String>> {
        let mut tx = self.db.context(Some(self.tenant.id), None).await;
        run(&mut tx, sql).await
    }

    async fn owner(&self, sql: &str) -> Result<u64, Option<String>> {
        let mut tx = self.db.as_owner(&self.tenant).await;
        run(&mut tx, sql).await
    }

    async fn link(&self, token: &Token, sql: &str) -> Result<u64, Option<String>> {
        let mut tx = self.db.token_context(token).await;
        run(&mut tx, sql).await
    }

    async fn change(&self, sql: &str) {
        let mut tx = self.db.context(Some(self.tenant.id), None).await;
        assert_eq!(run(&mut tx, sql).await, Ok(1), "{sql}");
        tx.commit().await.unwrap();
    }

    fn event(&self, proposal: Uuid, kind: &str, actor: Option<Uuid>) -> String {
        let actor = actor.map_or("NULL".to_owned(), |id| format!("'{id}'"));
        format!(
            "INSERT INTO proposal_events (id, tenant_id, proposal_id, type, actor_user_id, ip_hash)
             VALUES (gen_random_uuid(), '{}', '{proposal}', '{kind}', {actor}, sha256('ip'))",
            self.tenant.id
        )
    }
}

async fn run(conn: &mut PgConnection, sql: &str) -> Result<u64, Option<String>> {
    sqlx::query(AssertSqlSafe(sql.to_owned()))
        .execute(conn)
        .await
        .map(|done| done.rows_affected())
        .map_err(|error| sqlstate(&error))
}

fn refused(result: Result<u64, Option<String>>, code: Option<&str>, what: &str) {
    assert_eq!(result.unwrap_err().as_deref(), code, "{what}");
}

const APPROVE: &str = "UPDATE proposals SET status = 'approved', closed_at = now(),
                       decision_name = 'Maria'";

#[tokio::test]
async fn link_so_alcanca_a_propria_proposta() {
    let (shop, other) = (Shop::new().await, Shop::new().await);
    let (id, token) = shop.proposal(1, "sent").await;
    let second = shop.new_budget(2).await;
    shop.try_proposal(second, 1, "sent", &[]).await.unwrap();
    other.proposal(1, "sent").await;

    let mut tx = shop.db.token_context(&token).await;
    let visible: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM proposals")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(visible, [id]);
    for table in [
        "tenants",
        "customers",
        "budgets",
        "budget_items",
        "proposal_events",
        "tenant_memberships",
        "tenant_invitations",
        "audit_logs",
    ] {
        let rows: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(rows, 0, "{table}");
    }
}

#[tokio::test]
async fn link_trocado_cancelado_ou_inventado_nao_le_nada() {
    let shop = Shop::new().await;
    let (id, replaced) = shop.proposal(1, "sent").await;
    shop.change(&format!(
        "UPDATE proposals SET link_id = gen_random_uuid(), link_hash = sha256('{id}')
         WHERE id = '{id}'"
    ))
    .await;
    let budget = shop.new_budget(2).await;
    let (id, canceled) = shop.try_proposal(budget, 1, "sent", &[]).await.unwrap();
    shop.change(&format!(
        "UPDATE proposals SET status = 'canceled', closed_at = now(), link_id = NULL,
                link_hash = NULL WHERE id = '{id}'"
    ))
    .await;
    for token in [replaced, canceled, Token::generate().unwrap()] {
        assert_eq!(shop.link(&token, "SELECT * FROM proposals").await, Ok(0));
        let opened = ProposalLinkTx::begin(&shop.db.app, &token).await.unwrap();
        assert!(opened.is_none());
    }
}

#[tokio::test]
async fn link_vencido_le_e_nao_responde() {
    let shop = Shop::new().await;
    let (_, token) = shop.proposal(1, "late").await;
    assert_eq!(shop.link(&token, "SELECT * FROM proposals").await, Ok(1));
    let view = "UPDATE proposals SET first_viewed_at = now(), last_viewed_at = now()";
    for sql in [APPROVE, view] {
        assert_eq!(shop.link(&token, sql).await, Ok(0), "{sql}");
    }

    let open = || async {
        let opened = ProposalLinkTx::begin(&shop.db.app, &token).await;
        opened.unwrap().unwrap()
    };
    let link = open().await;
    assert_eq!(link.proposal().state, ProposalState::Expired);
    assert_eq!(link.proposal().document, None);
    let answered = link.answer(Decision::Approved, "Maria", None, &TRACE).await;
    assert!(answered.unwrap().is_none());
    open().await.mark_viewed(&TRACE).await.unwrap();
    assert_eq!(
        shop.company("SELECT * FROM proposal_events").await,
        Ok(0),
        "nada foi registrado"
    );
}

#[tokio::test]
async fn link_ve_a_logo_so_enquanto_ve_o_documento() {
    for (state, expected) in [
        ("sent", 1),
        ("viewed", 1),
        ("approved", 1),
        ("rejected", 1),
        ("late", 0),
        ("expired", 0),
    ] {
        let (shop, other) = (Shop::new().await, Shop::new().await);
        for shop in [&shop, &other] {
            let id = shop.tenant.id;
            let sql = format!("INSERT INTO tenant_logos VALUES ('{id}', sha256('logo'))");
            shop.change(&sql).await;
        }
        let (_, token) = shop.proposal(1, state).await;
        let read = "SELECT * FROM tenant_logos";
        assert_eq!(shop.link(&token, read).await, Ok(expected), "{state}");
        let invented = Token::generate().unwrap();
        assert_eq!(shop.link(&invented, read).await, Ok(0));
        for sql in [
            "UPDATE tenant_logos SET image = sha256('x')",
            "DELETE FROM tenant_logos",
        ] {
            assert_eq!(shop.link(&token, sql).await, Ok(0), "{state}: {sql}");
        }
    }
}

#[tokio::test]
async fn link_so_responde() {
    let shop = Shop::new().await;
    let (id, token) = shop.proposal(1, "sent").await;
    for change in [
        "title = 'Outro'",
        "total = 1",
        "document = '{}'",
        "valid_until = valid_until + 1",
        "link_id = gen_random_uuid(), link_hash = sha256('x')",
        "sent_by = NULL",
        "status = 'canceled', closed_at = now(), link_id = NULL, link_hash = NULL",
        "status = 'expired', closed_at = now()",
    ] {
        let sql = format!("UPDATE proposals SET {change}");
        refused(shop.link(&token, &sql).await, GUARD, change);
    }
    let unsigned = "UPDATE proposals SET status = 'approved', closed_at = now()";
    refused(shop.link(&token, unsigned).await, DENIED, "sem nome");
    // Sem uma policy de exclusão, a linha está fora do alcance.
    let delete = format!("DELETE FROM proposals WHERE id = '{id}'");
    assert_eq!(shop.link(&token, &delete).await, Ok(0));
    let insert = format!(
        "INSERT INTO proposals (id, tenant_id, budget_id, version, title)
         VALUES (gen_random_uuid(), '{}', '{}', 2, 'Título')",
        shop.tenant.id, shop.budget
    );
    refused(shop.link(&token, &insert).await, DENIED, "inserir");
    assert_eq!(shop.link(&token, APPROVE).await, Ok(1));
}

#[tokio::test]
async fn link_nao_alcanca_o_que_ja_foi_respondido() {
    for state in ["approved", "rejected"] {
        let shop = Shop::new().await;
        let (_, token) = shop.proposal(1, state).await;
        // Nenhuma linha, e não a recusa do gatilho: a política já não mostra o que mudar.
        for sql in [APPROVE, "UPDATE proposals SET last_viewed_at = now()"] {
            assert_eq!(shop.link(&token, sql).await, Ok(0), "{state}: {sql}");
        }
    }
}

#[tokio::test]
async fn link_so_registra_o_que_aconteceu() {
    let shop = Shop::new().await;
    let (id, token) = shop.proposal(1, "sent").await;
    let budget = shop.new_budget(2).await;
    let (other, _) = shop.try_proposal(budget, 1, "approved", &[]).await.unwrap();
    for (proposal, kind, actor) in [
        (id, "approved", None),
        (id, "rejected", None),
        (id, "viewed", None),
        (id, "sent", None),
        (id, "canceled", None),
        (id, "superseded", None),
        (id, "link_replaced", None),
        (other, "approved", None),
    ] {
        let sql = shop.event(proposal, kind, actor);
        refused(shop.link(&token, &sql).await, DENIED, kind);
    }

    let mut tx = shop.db.token_context(&token).await;
    assert_eq!(run(&mut tx, APPROVE).await, Ok(1));
    let signed = shop.event(id, "approved", Some(shop.ana));
    run(&mut tx, "SAVEPOINT antes").await.unwrap();
    refused(run(&mut tx, &signed).await, DENIED, "com pessoa");
    run(&mut tx, "ROLLBACK TO antes").await.unwrap();
    let event = shop.event(id, "approved", None);
    assert_eq!(run(&mut tx, &event).await, Ok(1));
    refused(run(&mut tx, &event).await, REPEATED, "repetido");
}

#[tokio::test]
async fn empresa_nao_assina_pelo_cliente() {
    let shop = Shop::new().await;
    let (id, _) = shop.proposal(1, "sent").await;
    refused(shop.company(APPROVE).await, GUARD, "nome");
    let view = "UPDATE proposals SET first_viewed_at = now(), last_viewed_at = now()";
    refused(shop.company(view).await, GUARD, "visualização");
    for (kind, actor) in [("sent", None), ("viewed", Some(shop.ana))] {
        refused(
            shop.company(&shop.event(id, kind, actor)).await,
            DENIED,
            kind,
        );
    }
    // Sem pessoa, seria a assinatura do cliente: a política do link confere que é ele.
    let budget = shop.new_budget(2).await;
    let (viewed, _) = shop.try_proposal(budget, 1, "viewed", &[]).await.unwrap();
    let forged = shop.event(viewed, "viewed", None);
    refused(shop.company(&forged).await, DENIED, "vista sem pessoa");
    let sent = shop.event(id, "sent", Some(shop.ana));
    assert_eq!(shop.company(&sent).await, Ok(1));
}

#[tokio::test]
async fn proposta_enviada_nao_muda() {
    let shop = Shop::new().await;
    let budget = shop.new_budget(2).await;
    for (version, state) in (1..).zip(["sent", "rejected", "canceled", "expired"]) {
        let (id, _) = shop.proposal(version, state).await;
        for change in [
            "title = 'Outro'",
            "intro = 'Outra'",
            "terms = 'Outras'",
            "valid_until = valid_until + 1",
            "document = '{}'",
            "total = 1",
            "sent_at = now() + interval '1 second'",
            "version = 20",
            &format!("budget_id = '{budget}'"),
            "revision = revision + 1",
        ] {
            let sql = format!("UPDATE proposals SET {change} WHERE id = '{id}'");
            assert!(shop.company(&sql).await.is_err(), "{state}: {change}");
            refused(shop.owner(&sql).await, GUARD, change);
        }
        let delete = format!("DELETE FROM proposals WHERE id = '{id}'");
        refused(shop.company(&delete).await, GUARD, state);
        refused(shop.owner(&delete).await, GUARD, state);
    }
}

#[tokio::test]
async fn estados_finais_sao_finais() {
    let shop = Shop::new().await;
    for (number, from) in (2..).zip(SENT_STATES) {
        let budget = shop.new_budget(number).await;
        let (id, _) = shop.try_proposal(budget, 1, from, &[]).await.unwrap();
        for to in [
            "draft", "sent", "approved", "rejected", "expired", "canceled",
        ] {
            if to == from || (from, to) == ("late", "sent") {
                continue;
            }
            let link = if to == "canceled" {
                ", link_id = NULL, link_hash = NULL"
            } else {
                ""
            };
            let sql = format!(
                "UPDATE proposals SET status = '{to}', closed_at = coalesce(closed_at, now()){link}
                 WHERE id = '{id}'"
            );
            let allowed = matches!(
                (from, to),
                ("sent", "approved" | "rejected" | "canceled") | ("late", "expired")
            );
            let result = shop.company(&sql).await;
            if allowed {
                assert_eq!(result, Ok(1), "{from} → {to}");
            } else {
                refused(result, GUARD, &format!("{from} → {to}"));
            }
        }
        if matches!(from, "sent" | "late") {
            continue;
        }
        for change in [
            "closed_at = now() + interval '1 day'",
            "decision_name = 'Outra'",
            "decision_note = 'Outra'",
            "first_viewed_at = now(), last_viewed_at = now()",
        ] {
            let sql = format!("UPDATE proposals SET {change} WHERE id = '{id}'");
            refused(
                shop.company(&sql).await,
                GUARD,
                &format!("{from}: {change}"),
            );
        }
    }
}

#[tokio::test]
async fn trocar_link_so_quando_ele_abre_o_documento() {
    let shop = Shop::new().await;
    for (number, state) in (2..).zip(SENT_STATES) {
        let budget = shop.new_budget(number).await;
        let (id, _) = shop.try_proposal(budget, 1, state, &[]).await.unwrap();
        let sql = format!(
            "UPDATE proposals SET link_id = gen_random_uuid(), link_hash = sha256('{id}')
             WHERE id = '{id}'"
        );
        let result = shop.company(&sql).await;
        match state {
            "sent" | "approved" | "rejected" => assert_eq!(result, Ok(1), "{state}"),
            // Cancelada não tem link nenhum: a própria tabela recusa.
            "canceled" => refused(result, CHECK, state),
            _ => refused(result, GUARD, state),
        }
    }
}

#[tokio::test]
async fn um_rascunho_e_uma_viva_por_orcamento() {
    let shop = Shop::new().await;
    for (number, (first, second, accepted)) in (2..).zip([
        ("draft", "draft", false),
        ("sent", "sent", false),
        ("sent", "approved", false),
        ("approved", "approved", false),
        ("rejected", "sent", true),
        ("canceled", "approved", true),
        ("approved", "draft", true),
    ]) {
        let budget = shop.new_budget(number).await;
        shop.try_proposal(budget, 1, first, &[]).await.unwrap();
        let result = shop.try_proposal(budget, 2, second, &[]).await;
        let code = result.map(drop).map_err(|error| sqlstate(&error));
        let expected = if accepted {
            Ok(())
        } else {
            Err(REPEATED.map(str::to_owned))
        };
        assert_eq!(code, expected, "{first}, {second}");
    }
}

#[tokio::test]
async fn banco_confere_a_proposta() {
    let shop = Shop::new().await;
    for (state, changes) in [
        ("sent", vec![("document", "NULL")]),
        ("sent", vec![("total", "NULL")]),
        ("sent", vec![("sent_at", "NULL")]),
        ("sent", vec![("valid_until", "NULL")]),
        ("sent", vec![("link_id", "NULL"), ("link_hash", "NULL")]),
        ("sent", vec![("link_id", "NULL")]),
        ("sent", vec![("link_hash", "'curto'")]),
        ("sent", vec![("closed_at", "now()")]),
        ("sent", vec![("decision_name", "'Maria'")]),
        ("sent", vec![("first_viewed_at", "now()")]),
        (
            "canceled",
            vec![
                ("link_id", "gen_random_uuid()"),
                ("link_hash", "sha256('x')"),
            ],
        ),
        ("approved", vec![("closed_at", "NULL")]),
        ("draft", vec![("document", "'{}'")]),
        ("draft", vec![("version", "0")]),
        ("draft", vec![("version", "21")]),
        ("draft", vec![("title", "''")]),
    ] {
        let result = shop.try_proposal(shop.budget, 1, state, &changes).await;
        let error = result.map(drop).unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), CHECK, "{state}: {changes:?}");
    }
}

#[tokio::test]
async fn proposta_so_aponta_para_a_propria_empresa() {
    let (shop, other) = (Shop::new().await, Shop::new().await);
    let draft = |budget: Uuid| {
        format!(
            "INSERT INTO proposals (id, tenant_id, budget_id, version, title)
             VALUES (gen_random_uuid(), '{}', '{budget}', 1, 'Título')",
            shop.tenant.id
        )
    };
    let theirs = shop.company(&draft(other.budget)).await;
    refused(theirs, UNKNOWN, "orçamento");
    assert_eq!(shop.company(&draft(shop.budget)).await, Ok(1));
    let (id, _) = other.proposal(1, "sent").await;
    let event = shop.event(id, "sent", Some(shop.ana));
    refused(shop.company(&event).await, UNKNOWN, "evento");
}

#[tokio::test]
async fn proposta_nasce_rascunho() {
    let shop = Shop::new().await;
    for (column, value) in [
        ("status", "'sent'"),
        ("document", "'{}'"),
        ("total", "1"),
        ("link_hash", "sha256('x')"),
        ("sent_at", "now()"),
        ("decision_name", "'Maria'"),
    ] {
        let sql = format!(
            "INSERT INTO proposals (id, tenant_id, budget_id, version, title, {column})
             VALUES (gen_random_uuid(), '{}', '{}', 1, 'Título', {value})",
            shop.tenant.id, shop.budget
        );
        refused(shop.company(&sql).await, DENIED, column);
    }
}

#[tokio::test]
async fn eventos_so_crescem() {
    let shop = Shop::new().await;
    let (draft, _) = shop.proposal(1, "draft").await;
    let delete = format!("DELETE FROM proposals WHERE id = '{draft}'");
    assert_eq!(shop.company(&delete).await, Ok(1));
    let (id, _) = shop.proposal(2, "sent").await;
    shop.change(&shop.event(id, "sent", Some(shop.ana))).await;
    for sql in [
        "UPDATE proposal_events SET type = 'canceled'",
        "DELETE FROM proposal_events",
        "TRUNCATE proposal_events",
    ] {
        refused(shop.company(sql).await, DENIED, sql);
        refused(shop.owner(sql).await, GUARD, sql);
    }
}

#[tokio::test]
async fn excluir_a_conta_nao_apaga_a_proposta() {
    let shop = Shop::new().await;
    let bia = shop.db.user().await;
    let by = format!("'{bia}'");
    let changes = [("created_by", by.as_str()), ("sent_by", by.as_str())];
    let (id, _) = shop
        .try_proposal(shop.budget, 1, "sent", &changes)
        .await
        .unwrap();
    type Left = (Option<Uuid>, Option<Uuid>, String, Option<Vec<u8>>);
    let read = || async {
        let mut tx = shop.db.context(Some(shop.tenant.id), None).await;
        sqlx::query_as::<_, Left>(
            "SELECT created_by, sent_by, document::text, link_hash FROM proposals WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .unwrap()
    };
    let before = read().await;
    assert_eq!((before.0, before.1), (Some(bia), Some(bia)));
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(bia)
        .execute(&shop.db.owner)
        .await
        .unwrap();
    assert_eq!(read().await, (None, None, before.2, before.3));

    let stolen = format!("UPDATE proposals SET sent_by = '{}'", shop.ana);
    refused(shop.company(&stolen).await, GUARD, "assumir o envio");
}

#[tokio::test]
async fn dia_de_sao_paulo() {
    let db = TestDb::new().await;
    let end: OffsetDateTime = sqlx::query_scalar("SELECT app_day_end('2027-01-31')")
        .fetch_one(&db.app)
        .await
        .unwrap();
    assert_eq!(end, datetime!(2027-02-01 02:59:59.999999 UTC));
    let today: bool = sqlx::query_scalar(
        "SELECT app_today() = ((now() AT TIME ZONE 'UTC') - interval '3 hours')::date",
    )
    .fetch_one(&db.app)
    .await
    .unwrap();
    assert!(today);
    for (status, days, viewed, expected) in [
        ("sent", 0, false, "sent"),
        ("sent", 0, true, "viewed"),
        ("sent", -1, false, "expired"),
        ("sent", -1, true, "expired"),
        ("approved", -1, true, "approved"),
        ("draft", -1, false, "draft"),
    ] {
        let state: String = sqlx::query_scalar(
            "SELECT proposal_state($1, app_today() + $2, CASE WHEN $3 THEN now() END)",
        )
        .bind(status)
        .bind(days)
        .bind(viewed)
        .fetch_one(&db.app)
        .await
        .unwrap();
        assert_eq!(state, expected, "{status} {days} {viewed}");
    }
}

/// O que a API lê e grava com o link na mão.
#[tokio::test]
async fn transacao_do_link() {
    let shop = Shop::new().await;
    let (id, token) = shop.proposal(1, "sent").await;
    let open = || async {
        let opened = ProposalLinkTx::begin(&shop.db.app, &token).await;
        opened.unwrap().unwrap()
    };
    let link = open().await;
    let found = link.proposal();
    assert_eq!((found.id, found.tenant_id), (id, shop.tenant.id));
    assert_eq!(found.sent_by, Some(shop.ana));
    assert_eq!(found.state, ProposalState::Sent);
    assert_eq!(
        (found.company.as_str(), found.number),
        ("Empresa de teste", 1)
    );
    assert!(found.document.is_some());
    link.mark_viewed(&TRACE).await.unwrap();
    open().await.mark_viewed(&TRACE).await.unwrap();
    assert_eq!(open().await.proposal().state, ProposalState::Viewed);

    let note = Some("Preço alto");
    let first = open()
        .await
        .answer(Decision::Rejected, "Maria", note, &TRACE);
    let answered = first.await.unwrap().unwrap();
    assert_eq!(answered.state, ProposalState::Rejected);
    assert_eq!(answered.decision_name.as_deref(), Some("Maria"));
    assert!(answered.closed_at.is_some());
    let second = open()
        .await
        .answer(Decision::Approved, "Rita", None, &TRACE);
    assert!(second.await.unwrap().is_none());
    let link = open().await;
    assert_eq!(link.proposal().state, ProposalState::Rejected);
    assert_eq!(link.proposal().decision_name.as_deref(), Some("Maria"));
    assert!(link.proposal().closed_at.is_some());

    let mut tx = shop.db.context(Some(shop.tenant.id), None).await;
    let events: Vec<(String, Option<Uuid>, Vec<u8>)> =
        sqlx::query_as("SELECT type, actor_user_id, ip_hash FROM proposal_events ORDER BY id")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
    let expected = ["viewed", "rejected"].map(|kind| (kind.to_owned(), None, vec![7; 32]));
    assert_eq!(events, expected);
}

/// Quem abriu primeiro pode gravar depois: a data da última visita nunca vem antes da primeira.
#[tokio::test]
async fn visita_atrasada_nao_quebra_as_datas() {
    let shop = Shop::new().await;
    let (_, token) = shop.proposal(1, "sent").await;
    let open = || async {
        let opened = ProposalLinkTx::begin(&shop.db.app, &token).await;
        opened.unwrap().unwrap()
    };
    let late = open().await;
    open().await.mark_viewed(&TRACE).await.unwrap();
    late.mark_viewed(&TRACE).await.unwrap();
}
