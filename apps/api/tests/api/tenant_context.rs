//! Contextos de RLS abertos pela API, catálogo de permissões e auditoria por empresa.
use api::{
    app::Settings,
    modules::tenants::{Permission, Role, TenantContext, TenantTx, TokenTx, UserTx},
    shared::{
        audit::{self, AuditEvent, TenantAction},
        request::RequestContext,
        secret::Secret,
    },
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::common::{
    MATRIX, TestDb, TestTenant,
    app::{AUDIT_IP_KEY, ORIGIN, SHARE_LINK_KEY},
    app_pool,
};

/// Empresa, pessoa e link que o banco enxerga nesta conexão.
type Current = (Option<Uuid>, Option<Uuid>, Option<Vec<u8>>);

async fn current(conn: &mut PgConnection) -> Current {
    sqlx::query_as("SELECT app_current_tenant(), app_current_user_id(), app_current_token_hash()")
        .fetch_one(conn)
        .await
        .unwrap()
}

async fn context_of(db: &TestDb, user: Uuid, tenant: &TestTenant) -> TenantContext {
    let mut tx = UserTx::begin(&db.app, user).await.unwrap();
    let membership = tx.membership(&tenant.slug).await.unwrap().unwrap();
    *membership.context()
}

async fn record(conn: &mut PgConnection, entity: Uuid, changes: Option<Value>) {
    let settings = Settings {
        app_origin: ORIGIN.into(),
        audit_ip_key: Secret::new(AUDIT_IP_KEY),
        share_link_key: Secret::new(SHARE_LINK_KEY),
    };
    let request = RequestContext {
        ip: [203, 0, 113, 10].into(),
        user_agent: None,
        request_id: None,
    };
    let event = AuditEvent {
        action: TenantAction::TenantUpdated.into(),
        actor: None,
        entity: Some(("teste", entity)),
        changes,
    };
    audit::record(conn, &settings, &request, event)
        .await
        .unwrap();
}

async fn visible_events(conn: &mut PgConnection) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM audit_logs")
        .fetch_one(conn)
        .await
        .unwrap()
}

#[tokio::test]
async fn vinculo_so_existe_para_quem_participa() {
    let db = TestDb::new().await;
    let (ana, bia) = (db.user().await, db.user().await);
    let tenant = db.tenant(ana).await;

    let mut tx = UserTx::begin(&db.app, ana).await.unwrap();
    let membership = tx.membership(&tenant.slug).await.unwrap().unwrap();
    assert_eq!(membership.slug, tenant.slug);
    assert_eq!(membership.name, "Empresa de teste");
    assert_eq!(membership.role, Role::Owner);
    assert_eq!(membership.permissions, Permission::ALL);
    let invented = tx.membership("endereco-inventado").await.unwrap();
    assert!(invented.is_none(), "{invented:?}");

    let mut tx = UserTx::begin(&db.app, bia).await.unwrap();
    let foreign = tx.membership(&tenant.slug).await.unwrap();
    assert!(foreign.is_none(), "{foreign:?}");
}

#[tokio::test]
async fn abrir_um_contexto_limpa_os_outros() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    db.tenant(ana).await;
    let context = context_of(&db, ana, &tenant).await;

    let mut person = UserTx::begin(&db.app, ana).await.unwrap();
    assert_eq!(current(person.conn()).await, (None, Some(ana), None));
    let mut tx = person.enter(&context).await.unwrap();
    assert_eq!(current(tx.conn()).await, (Some(tenant.id), None, None));
    // A pessoa participa de outra empresa, que não pode aparecer nesta.
    let visible: Vec<Uuid> = sqlx::query_scalar("SELECT tenant_id FROM tenant_memberships")
        .fetch_all(tx.conn())
        .await
        .unwrap();
    assert_eq!(visible, [tenant.id]);
    drop(tx);

    // Quem tem o link vê só o convite: nem a empresa dele, nem quem participa.
    let (_, token) = db.invite(&tenant, ana, "bia@exemplo.com", "sales").await;
    let mut link = TokenTx::begin(&db.app, &token).await.unwrap().unwrap();
    let hash = token.hash().to_vec();
    assert_eq!(current(link.conn()).await, (None, None, Some(hash)));
    let visible: (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM tenants), (SELECT count(*) FROM tenant_memberships),
                (SELECT count(*) FROM tenant_invitations)",
    )
    .fetch_one(link.conn())
    .await
    .unwrap();
    assert_eq!(visible, (0, 0, 1));
    let mut tx = link.enter(ana).await.unwrap();
    assert_eq!(current(tx.conn()).await, (Some(tenant.id), None, None));
}

#[tokio::test]
async fn contexto_nao_sobrevive_a_transacao() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    let context = context_of(&db, ana, &tenant).await;
    // Uma conexão só: a próxima consulta reaproveita a mesma da transação.
    let pool = app_pool(1);

    let tx = UserTx::begin(&pool, ana).await.unwrap();
    tx.commit().await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(current(&mut conn).await, (None, None, None));
    drop(conn);

    let abandoned = TenantTx::begin(&pool, &context).await.unwrap();
    drop(abandoned);
    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(current(&mut conn).await, (None, None, None));
}

#[tokio::test]
async fn auditoria_recebe_a_empresa_da_transacao() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    let context = context_of(&db, ana, &tenant).await;
    let changes = json!({ "campo": { "from": "a", "to": "b" } });
    let (inside, outside) = (Uuid::now_v7(), Uuid::now_v7());

    let mut tx = TenantTx::begin(&db.app, &context).await.unwrap();
    record(tx.conn(), inside, Some(changes.clone())).await;
    tx.commit().await.unwrap();
    record(&mut db.app.acquire().await.unwrap(), outside, None).await;

    assert_eq!(
        db.events(tenant.id).await,
        [("tenant.updated".to_owned(), None, changes)]
    );
    let owner: Option<Uuid> =
        sqlx::query_scalar("SELECT tenant_id FROM audit_logs WHERE entity_id = $1")
            .bind(outside)
            .fetch_one(&db.owner)
            .await
            .unwrap();
    assert_eq!(owner, None);
}

#[tokio::test]
async fn empresa_le_so_a_propria_auditoria() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let (a, b) = (db.tenant(ana).await, db.tenant(ana).await);

    let context = context_of(&db, ana, &b).await;
    let mut inside_b = TenantTx::begin(&db.app, &context).await.unwrap();
    record(inside_b.conn(), b.id, None).await;
    assert_eq!(visible_events(inside_b.conn()).await, 1);
    inside_b.commit().await.unwrap();

    let context = context_of(&db, ana, &a).await;
    let mut inside_a = TenantTx::begin(&db.app, &context).await.unwrap();
    assert_eq!(visible_events(inside_a.conn()).await, 0);
}

/// O código e as tabelas dizem a mesma coisa, e os dois seguem a matriz da especificação.
#[tokio::test]
async fn catalogo_bate_com_o_codigo() {
    let db = TestDb::new().await;
    let mut from_code: Vec<&str> = Role::ALL.map(Role::key).into();
    from_code.sort_unstable();
    let roles: Vec<String> =
        sqlx::query_scalar(r#"SELECT key FROM roles ORDER BY key COLLATE "C""#)
            .fetch_all(&db.app)
            .await
            .unwrap();
    assert_eq!(roles, from_code);

    let mut from_code: Vec<&str> = Permission::ALL.map(Permission::key).into();
    from_code.sort_unstable();
    let permissions: Vec<String> =
        sqlx::query_scalar(r#"SELECT key FROM permissions ORDER BY key COLLATE "C""#)
            .fetch_all(&db.app)
            .await
            .unwrap();
    assert_eq!(permissions, from_code);

    let mut expected: Vec<(String, String)> = MATRIX
        .iter()
        .flat_map(|(role, granted)| {
            granted
                .iter()
                .map(|permission| ((*role).to_owned(), (*permission).to_owned()))
        })
        .collect();
    expected.sort_unstable();
    let mut granted: Vec<(String, String)> =
        sqlx::query_as("SELECT role_key, permission_key FROM role_permissions")
            .fetch_all(&db.app)
            .await
            .unwrap();
    granted.sort_unstable();
    assert_eq!(granted, expected);
}

/// A chave usada no banco é a mesma que sai no JSON.
#[test]
fn chave_do_json_e_a_do_banco() {
    for role in Role::ALL {
        assert_eq!(json!(role), role.key());
        assert_eq!(Role::parse(role.key()), Some(role));
    }
    for permission in Permission::ALL {
        assert_eq!(json!(permission), permission.key());
        assert_eq!(Permission::parse(permission.key()), Some(permission));
    }
    assert_eq!(Role::parse("Owner"), None);
    assert_eq!(Permission::parse("tenant.delete"), None);
}

#[tokio::test]
async fn pessoa_sabe_se_participa_da_empresa() {
    let db = TestDb::new().await;
    let (ana, bia) = (db.user().await, db.user().await);
    let tenant = db.tenant(ana).await;
    let mut tx = UserTx::begin(&db.app, ana).await.unwrap();
    assert_eq!(tx.belongs_to(tenant.id).await.unwrap(), Some(tenant.slug));
    assert_eq!(tx.belongs_to(Uuid::now_v7()).await.unwrap(), None);
    let mut tx = UserTx::begin(&db.app, bia).await.unwrap();
    assert_eq!(tx.belongs_to(tenant.id).await.unwrap(), None);
}
