//! Regras garantidas pelo próprio banco para orçamentos, itens e numeração.
use api::modules::tenants::{TenantTx, UserTx};
use sqlx::{AssertSqlSafe, Postgres, Transaction};
use uuid::Uuid;

use crate::common::{TestDb, TestTenant, sqlstate};

type Tx = Transaction<'static, Postgres>;

async fn customer(tx: &mut Tx, tenant: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO customers (id, tenant_id, kind, name, search_text)
         VALUES ($1, $2, 'person', 'Cliente', 'cliente')",
    )
    .bind(id)
    .bind(tenant)
    .execute(&mut **tx)
    .await
    .unwrap();
    id
}

async fn catalog_item(tx: &mut Tx, tenant: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO catalog_items (id, tenant_id, kind, name, unit, unit_price, search_text)
         VALUES ($1, $2, 'service', 'Item', 'un', 10, 'item')",
    )
    .bind(id)
    .bind(tenant)
    .execute(&mut **tx)
    .await
    .unwrap();
    id
}

async fn budget(
    tx: &mut Tx,
    tenant: Uuid,
    customer: Uuid,
    number: i32,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO budgets (id, tenant_id, number, customer_id, title, search_text)
         VALUES ($1, $2, $3, $4, 'Título', 'titulo')",
    )
    .bind(id)
    .bind(tenant)
    .bind(number)
    .bind(customer)
    .execute(&mut **tx)
    .await?;
    Ok(id)
}

async fn item(
    tx: &mut Tx,
    tenant: Uuid,
    budget: Uuid,
    catalog_item: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO budget_items
           (id, tenant_id, budget_id, position, catalog_item_id, name, unit, quantity, unit_price,
            line_total)
         VALUES (gen_random_uuid(), $1, $2, 1, $3, 'Item', 'un', 1, 10, 10)",
    )
    .bind(tenant)
    .bind(budget)
    .bind(catalog_item)
    .execute(&mut **tx)
    .await
    .map(drop)
}

/// Empresa com um cliente, um item do catálogo e um orçamento com esse item.
async fn filled(db: &TestDb, owner: Uuid) -> (TestTenant, [Uuid; 3]) {
    let tenant = db.tenant(owner).await;
    let mut tx = db.context(Some(tenant.id), None).await;
    let customer = customer(&mut tx, tenant.id).await;
    let catalog = catalog_item(&mut tx, tenant.id).await;
    let budget = budget(&mut tx, tenant.id, customer, 1).await.unwrap();
    item(&mut tx, tenant.id, budget, Some(catalog))
        .await
        .unwrap();
    sqlx::query("INSERT INTO budget_counters (tenant_id, last_number) VALUES ($1, 1)")
        .bind(tenant.id)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    (tenant, [customer, catalog, budget])
}

#[tokio::test]
async fn orcamento_so_aponta_para_a_propria_empresa() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let (own, [_, catalog, mine]) = filled(&db, ana).await;
    let (_, [their_customer, their_catalog, theirs]) = filled(&db, ana).await;

    let mut tx = db.context(Some(own.id), None).await;
    let error = budget(&mut tx, own.id, their_customer, 2)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"));
    for (budget, catalog) in [(theirs, catalog), (mine, their_catalog)] {
        let mut tx = db.context(Some(own.id), None).await;
        sqlx::query("DELETE FROM budget_items")
            .execute(&mut *tx)
            .await
            .unwrap();
        let error = item(&mut tx, own.id, budget, Some(catalog))
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some("23503"));
    }
}

#[tokio::test]
async fn numero_nao_se_repete_na_empresa() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    // As duas empresas têm o orçamento 1.
    let (own, [customer, ..]) = filled(&db, ana).await;
    filled(&db, ana).await;
    let mut tx = db.context(Some(own.id), None).await;
    let error = budget(&mut tx, own.id, customer, 1).await.unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23505"));
}

#[tokio::test]
async fn banco_confere_os_valores() {
    let db = TestDb::new().await;
    let (tenant, _) = filled(&db, db.user().await).await;
    for (sql, accepted) in [
        ("subtotal = 10, discount_total = 1, total = 9", true),
        ("subtotal = 10, discount_total = 1, total = 10", false),
        ("subtotal = 1, discount_total = 2, total = -1", false),
        ("discount_kind = 'percent', discount_value = 100", true),
        ("discount_kind = 'amount', discount_value = 500", true),
        ("discount_kind = 'percent'", false),
        ("discount_value = 1", false),
        ("discount_kind = 'amount', discount_value = 0", false),
        ("discount_kind = 'percent', discount_value = 100.01", false),
    ] {
        let mut tx = db.context(Some(tenant.id), None).await;
        let result = sqlx::query(AssertSqlSafe(format!("UPDATE budgets SET {sql}")))
            .execute(&mut *tx)
            .await;
        let state = result.err().and_then(|error| sqlstate(&error));
        assert_eq!(
            state.as_deref(),
            (!accepted).then_some("23514"),
            "budgets: {sql}"
        );
    }

    // Os itens são regravados inteiros, então aqui cada caso é uma linha nova.
    for (columns, values, accepted) in [
        ("position", "2", true),
        ("position", "200", true),
        ("position", "0", false),
        ("position", "201", false),
        ("quantity", "0", false),
        ("quantity", "0.001", true),
        ("discount_kind, discount_value", "'percent', 0", false),
        ("discount_kind, discount_value", "'percent', 100.01", false),
        ("discount_kind, discount_value", "'percent', NULL", false),
        ("discount_kind, discount_value", "'amount', 5", true),
    ] {
        let defaults = [("position", "3"), ("quantity", "1")]
            .into_iter()
            .filter(|(name, _)| *name != columns);
        let (mut names, mut data) = (columns.to_owned(), values.to_owned());
        for (name, value) in defaults {
            names = format!("{names}, {name}");
            data = format!("{data}, {value}");
        }
        let sql = format!(
            "INSERT INTO budget_items
               (id, tenant_id, budget_id, name, unit, unit_price, line_total, {names})
             SELECT gen_random_uuid(), tenant_id, id, 'Item', 'un', 10, 10, {data} FROM budgets"
        );
        let mut tx = db.context(Some(tenant.id), None).await;
        let result = sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await;
        let state = result.err().and_then(|error| sqlstate(&error));
        assert_eq!(
            state.as_deref(),
            (!accepted).then_some("23514"),
            "budget_items: {columns} = {values}"
        );
    }
}

#[tokio::test]
async fn orcamento_nao_muda_de_dono() {
    let db = TestDb::new().await;
    let (tenant, _) = filled(&db, db.user().await).await;
    for sql in [
        "UPDATE budgets SET id = id",
        "UPDATE budgets SET tenant_id = tenant_id",
        "UPDATE budgets SET number = number",
        "UPDATE budgets SET created_by = created_by",
        "UPDATE budget_items SET name = name",
        "UPDATE budget_items SET budget_id = budget_id",
        "UPDATE budget_counters SET tenant_id = tenant_id",
        "DELETE FROM budget_counters",
    ] {
        let mut tx = db.context(Some(tenant.id), None).await;
        let error = sqlx::query(sql).execute(&mut *tx).await.unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some("42501"), "{sql}");
    }
}

#[tokio::test]
async fn excluir_a_empresa_leva_os_orcamentos() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let (tenant, [_, _, budget]) = filled(&db, ana).await;
    let mut tx = db.context(Some(tenant.id), None).await;
    sqlx::query(
        "INSERT INTO budget_events (id, tenant_id, budget_id, type, actor_user_id)
         VALUES ($1, $2, $3, 'created', $4)",
    )
    .bind(Uuid::now_v7())
    .bind(tenant.id)
    .bind(budget)
    .bind(ana)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let mut tx = db.as_owner(&tenant).await;
    let deleted = sqlx::query("DELETE FROM tenants WHERE id = $1")
        .bind(tenant.id)
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(deleted.rows_affected(), 1);
    for table in [
        "customers",
        "catalog_items",
        "budgets",
        "budget_items",
        "budget_counters",
    ] {
        let left: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(left, 0, "{table}");
    }
    // Só a API lê os eventos: para a dona, a tabela pareceria sempre vazia.
    sqlx::query("SET LOCAL ROLE app_user")
        .execute(&mut *tx)
        .await
        .unwrap();
    let events: i64 = sqlx::query_scalar("SELECT count(*) FROM budget_events")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(events, 0);
}

#[tokio::test]
async fn foto_unica_do_banco() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    let mut person = UserTx::begin(&db.app, ana).await.unwrap();
    let context = *person
        .membership(&tenant.slug)
        .await
        .unwrap()
        .unwrap()
        .context();
    drop(person);

    let mut snapshot = TenantTx::begin_snapshot(&db.app, &context).await.unwrap();
    for _ in 0..2 {
        let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM customers")
            .fetch_one(snapshot.conn())
            .await
            .unwrap();
        assert_eq!(seen, 0);
        let mut tx = db.context(Some(tenant.id), None).await;
        customer(&mut tx, tenant.id).await;
        tx.commit().await.unwrap();
    }
    let error = sqlx::query("DELETE FROM customers")
        .execute(snapshot.conn())
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("25006"));
}
