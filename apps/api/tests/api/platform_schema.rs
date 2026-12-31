//! O que o banco garante na administração do Moxeva: o que ela alcança, o que fica registrado e a
//! empresa suspensa que não muda nada. Tudo direto no banco, sem passar pela API.
use sqlx::{AssertSqlSafe, Executor, PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    common::{TestDb, TestTenant, sqlstate, unique_email},
    tenant_isolation::company,
};

const DENIED: Option<&str> = Some("42501");
const SUSPENDED: Option<&str> = Some("MX001");

/// Tudo o que o `app_admin` alcança, por extenso: tabela, privilégio e colunas. Um privilégio novo
/// falha aqui até alguém decidir que ele cabe na ADR-0020.
const REACH: [(&str, &str, &str); 20] = [
    (
        "audit_logs",
        "INSERT",
        "id tenant_id actor_user_id action entity_type entity_id changes ip_hash user_agent request_id created_at",
    ),
    (
        "audit_logs",
        "SELECT",
        "id tenant_id actor_user_id action entity_type entity_id changes created_at",
    ),
    ("customers", "SELECT", "tenant_id archived_at"),
    (
        "plans",
        "SELECT",
        "key name price_monthly max_members max_customers max_proposals_month position",
    ),
    ("platform_admins", "SELECT", "user_id granted_at"),
    ("platform_sessions", "DELETE", "*"),
    (
        "platform_sessions",
        "INSERT",
        "token_hash user_id session_id",
    ),
    (
        "platform_sessions",
        "SELECT",
        "token_hash user_id session_id created_at last_seen_at expires_at",
    ),
    (
        "platform_sessions",
        "UPDATE",
        "token_hash created_at last_seen_at expires_at",
    ),
    ("proposals", "SELECT", "tenant_id version sent_at"),
    (
        "subscriptions",
        "SELECT",
        "tenant_id plan_key next_plan_key next_plan_on",
    ),
    (
        "subscriptions",
        "UPDATE",
        "plan_key next_plan_key next_plan_on",
    ),
    ("tenant_blocks", "DELETE", "*"),
    ("tenant_blocks", "INSERT", "tenant_id kind reason"),
    ("tenant_blocks", "SELECT", "tenant_id kind reason since"),
    ("tenant_blocks", "UPDATE", "reason"),
    (
        "tenant_invitations",
        "SELECT",
        "tenant_id expires_at accepted_at revoked_at",
    ),
    ("tenant_memberships", "SELECT", "tenant_id user_id role_key"),
    ("tenants", "SELECT", "id slug name created_at"),
    ("users", "SELECT", "id email name"),
];

/// Percorre todas as tabelas e colunas que existem, e não uma lista delas.
#[tokio::test]
async fn app_admin_so_alcanca_estas_colunas() {
    let db = TestDb::new().await;
    let mut found: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT c.relname::text, p.kind, string_agg(a.attname, ' ' ORDER BY a.attnum)
         FROM pg_class c JOIN pg_attribute a ON a.attrelid = c.oid,
              unnest(ARRAY['SELECT', 'INSERT', 'UPDATE', 'REFERENCES']) p(kind)
         WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
           AND a.attnum > 0 AND NOT a.attisdropped
           AND has_column_privilege('app_admin', c.oid, a.attnum, p.kind)
         GROUP BY 1, 2
         UNION ALL
         SELECT c.relname::text, p.kind, '*'
         FROM pg_class c, unnest(ARRAY['DELETE', 'TRUNCATE', 'TRIGGER']) p(kind)
         WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
           AND has_table_privilege('app_admin', c.oid, p.kind)",
    )
    .fetch_all(&db.owner)
    .await
    .unwrap();
    found.sort();
    let mut expected =
        REACH.map(|(table, kind, columns)| (table.to_owned(), kind.to_owned(), columns.to_owned()));
    expected.sort();
    assert_eq!(found, expected);

    // Uma função que roda com os privilégios de outra pessoa seria uma porta fora desta lista.
    let doors: Vec<String> = sqlx::query_scalar(
        "SELECT proname::text FROM pg_proc
         WHERE pronamespace = 'public'::regnamespace AND prosecdef",
    )
    .fetch_all(&db.owner)
    .await
    .unwrap();
    assert!(doors.is_empty(), "{doors:?}");
}

async fn refused(pool: &PgPool, sql: &str) -> Option<String> {
    let mut tx = pool.begin().await.unwrap();
    let result = tx.execute(AssertSqlSafe(sql.to_owned())).await;
    tx.rollback().await.unwrap();
    result.err().and_then(|error| sqlstate(&error))
}

#[tokio::test]
async fn app_admin_nao_le_negocios_nem_senhas() {
    let db = TestDb::new().await;
    company(&db).await;
    for sql in [
        "SELECT name FROM customers",
        "SELECT * FROM customers",
        "SELECT document FROM proposals",
        "SELECT total FROM proposals",
        "SELECT link_hash FROM proposals",
        "SELECT link_id FROM proposals",
        "SELECT password_hash FROM users",
        "SELECT * FROM users",
        "SELECT email FROM tenant_invitations",
        "SELECT token_hash FROM tenant_invitations",
        "SELECT proposal_terms FROM tenants",
        "SELECT document FROM tenants",
        "SELECT ip_hash FROM audit_logs",
        "SELECT user_agent FROM audit_logs",
        "SELECT request_id FROM audit_logs",
        "SELECT provider FROM subscriptions",
        "SELECT 1 FROM user_sessions",
        "SELECT 1 FROM auth_tokens",
        "SELECT 1 FROM budgets",
        "SELECT 1 FROM budget_items",
        "SELECT 1 FROM catalog_items",
        "SELECT 1 FROM customer_contacts",
        "SELECT 1 FROM tenant_logos",
    ] {
        assert_eq!(refused(&db.admin, sql).await.as_deref(), DENIED, "{sql}");
    }
    // O que ele pode: contar.
    for sql in [
        "SELECT count(archived_at) FROM customers",
        "SELECT count(sent_at) FROM proposals",
    ] {
        assert_eq!(refused(&db.admin, sql).await, None, "{sql}");
    }
}

#[tokio::test]
async fn app_admin_so_grava_o_que_e_dele() {
    let db = TestDb::new().await;
    let user = db.user().await;
    let tenant = db.tenant(user).await.id;
    let block = |columns: &str, values: &str| {
        format!("INSERT INTO tenant_blocks (tenant_id, {columns}) VALUES ('{tenant}', {values})")
    };
    for (sql, code) in [
        (block("kind, reason", "'suspended', 'abuse'"), None),
        (block("kind, reason", "'closing', 'abuse'"), DENIED),
        (
            block("kind, reason", "'suspended', 'atrasou'"),
            Some("23514"),
        ),
        (
            block(
                "kind, reason, since",
                "'suspended', 'abuse', now() - interval '1 year'",
            ),
            DENIED,
        ),
        (
            format!("INSERT INTO platform_admins (user_id) VALUES ('{user}')"),
            DENIED,
        ),
        ("DELETE FROM platform_admins".into(), DENIED),
        (
            "UPDATE platform_admins SET granted_at = now()".into(),
            DENIED,
        ),
        ("UPDATE tenants SET name = 'x'".into(), DENIED),
        ("DELETE FROM tenants".into(), DENIED),
        ("UPDATE users SET name = 'x'".into(), DENIED),
        ("DELETE FROM users".into(), DENIED),
        ("UPDATE plans SET price_monthly = 0".into(), DENIED),
        (
            format!("INSERT INTO subscriptions (tenant_id) VALUES ('{tenant}')"),
            DENIED,
        ),
        ("DELETE FROM subscriptions".into(), DENIED),
        ("DELETE FROM customers".into(), DENIED),
        ("DELETE FROM proposals".into(), DENIED),
        ("DELETE FROM audit_logs".into(), DENIED),
        ("UPDATE audit_logs SET action = 'x'".into(), DENIED),
    ] {
        assert_eq!(refused(&db.admin, &sql).await.as_deref(), code, "{sql}");
    }
    // A outra role da API não chega perto.
    for sql in [
        "SELECT 1 FROM platform_admins",
        "SELECT 1 FROM platform_sessions",
        "INSERT INTO platform_admins (user_id) VALUES (gen_random_uuid())",
        "DELETE FROM platform_sessions",
    ] {
        assert_eq!(refused(&db.app, sql).await.as_deref(), DENIED, "{sql}");
    }
}

/// `app_owner` participa de `app_admin` e herdaria as regras dele: passaria a ver tudo, e os testes
/// que contam com o isolamento dela mentiriam.
#[tokio::test]
async fn a_dona_continua_sem_ver_as_empresas() {
    let db = TestDb::new().await;
    let tenant = company(&db).await;
    db.suspend(tenant, "abuse").await;
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT relname::text FROM pg_class
         WHERE relnamespace = 'public'::regnamespace AND relforcerowsecurity
           -- Esta tem uma regra que só existe no banco de testes.
           AND relname <> 'audit_logs'
         ORDER BY 1",
    )
    .fetch_all(&db.owner)
    .await
    .unwrap();
    assert!(tables.len() >= 15, "{tables:?}");
    for table in tables {
        let rows: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .fetch_one(&db.owner)
            .await
            .unwrap();
        assert_eq!(rows, 0, "{table}");
    }
    // Nem a auditoria: a única regra para ela, fora a dos testes, é a da administração.
    let open: Vec<String> = sqlx::query_scalar(
        "SELECT policyname::text FROM pg_policies
         WHERE 'app_admin' = ANY (roles)
           AND coalesce(qual, with_check) NOT LIKE '%CURRENT_USER = ''app_admin''%'",
    )
    .fetch_all(&db.owner)
    .await
    .unwrap();
    assert!(open.is_empty(), "{open:?}");
}

#[tokio::test]
async fn auditoria_da_plataforma_tem_dono() {
    let db = TestDb::new().await;
    let user = db.user().await;
    let tenant = db.tenant(user).await.id;
    let (tenant, user) = (format!("'{tenant}'"), format!("'{user}'"));
    let event = |tenant: &str, actor: &str, action: &str, ip: &str, agent: &str| {
        format!(
            "INSERT INTO audit_logs (id, tenant_id, actor_user_id, action, ip_hash, user_agent)
             VALUES (gen_random_uuid(), {tenant}, {actor}, '{action}', {ip}, {agent})"
        )
    };
    let (none, ip) = ("NULL", "sha256('ip')");
    for (sql, allowed) in [
        // Na trilha da administração, com quem fez.
        (event(none, &user, "platform.login", ip, "'x'"), true),
        (
            event(none, &user, "platform.tenant_viewed", ip, "'x'"),
            true,
        ),
        (event(none, none, "platform.login", ip, "'x'"), false),
        (
            event(none, none, "platform.tenant_suspended", ip, "'x'"),
            false,
        ),
        // O comando do servidor não sabe quem o digitou.
        (
            event(none, none, "platform.admin_granted", none, none),
            true,
        ),
        (
            event(none, none, "platform.admin_revoked", none, none),
            true,
        ),
        // Não se passa por outra pessoa nem por outra trilha.
        (event(none, &user, "auth.login", ip, "'x'"), false),
        (event(&tenant, &user, "tenant.updated", none, none), false),
        (event(&tenant, none, "tenant.updated", none, none), false),
        // Na trilha da empresa, só três ações, e sem dizer quem.
        (
            event(&tenant, none, "platform.plan_changed", none, none),
            true,
        ),
        (
            event(&tenant, none, "platform.tenant_suspended", none, none),
            true,
        ),
        (
            event(&tenant, none, "platform.tenant_reactivated", none, none),
            true,
        ),
        (
            event(&tenant, none, "platform.tenant_viewed", none, none),
            false,
        ),
        (
            event(&tenant, none, "platform.admin_granted", none, none),
            false,
        ),
        (
            event(&tenant, &user, "platform.plan_changed", none, none),
            false,
        ),
        (
            event(&tenant, none, "platform.plan_changed", ip, none),
            false,
        ),
        (
            event(&tenant, none, "platform.plan_changed", none, "'x'"),
            false,
        ),
    ] {
        let expected = if allowed { None } else { DENIED };
        assert_eq!(refused(&db.admin, &sql).await.as_deref(), expected, "{sql}");
    }

    // A empresa não se passa pela administração.
    for actor in [none, &user] {
        for tenant_id in [none, &tenant] {
            let sql = event(tenant_id, actor, "platform.tenant_reactivated", none, none);
            let mut tx = db
                .context(Some(tenant.trim_matches('\'').parse().unwrap()), None)
                .await;
            let error = tx.execute(AssertSqlSafe(sql.clone())).await.unwrap_err();
            assert_eq!(sqlstate(&error).as_deref(), DENIED, "{sql}");
        }
    }
}

#[tokio::test]
async fn empresa_nao_le_o_registro_da_administracao() {
    let db = TestDb::new().await;
    let user = db.user().await;
    let tenant = db.tenant(user).await.id;
    for (tenant_id, actor, action) in [
        (None, Some(user), "platform.tenant_viewed"),
        (None, Some(user), "platform.plan_changed"),
        (Some(tenant), None, "platform.plan_changed"),
    ] {
        sqlx::query(
            "INSERT INTO audit_logs (id, tenant_id, actor_user_id, action, entity_type, entity_id)
             VALUES ($1, $2, $3, $4, 'tenant', $5)",
        )
        .bind(Uuid::now_v7())
        .bind(tenant_id)
        .bind(actor)
        .bind(action)
        .bind(tenant)
        .execute(&db.admin)
        .await
        .unwrap();
    }
    let sql = "SELECT action, actor_user_id FROM audit_logs WHERE entity_id = $1 ORDER BY id";
    let mut tx = db.context(Some(tenant), None).await;
    let seen: Vec<(String, Option<Uuid>)> = sqlx::query_as(sql)
        .bind(tenant)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(seen, [("platform.plan_changed".to_owned(), None)]);

    // E a administração lê só a trilha dela, nunca a da empresa.
    let seen: Vec<(String, Option<Uuid>)> = sqlx::query_as(sql)
        .bind(tenant)
        .fetch_all(&db.admin)
        .await
        .unwrap();
    assert_eq!(
        seen,
        ["platform.tenant_viewed", "platform.plan_changed"].map(|a| (a.to_owned(), Some(user)))
    );
    let foreign: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_logs
         WHERE tenant_id IS NOT NULL OR NOT starts_with(action, 'platform.')",
    )
    .fetch_one(&db.admin)
    .await
    .unwrap();
    assert_eq!(foreign, 0);
}

/// Pelo catálogo: uma tabela nova sem o gatilho aparece aqui. O que sobra é o que continua possível
/// com a empresa suspensa.
#[tokio::test]
async fn toda_tabela_de_empresa_recusa_quando_suspensa() {
    let db = TestDb::new().await;
    let open: Vec<(String, String)> = sqlx::query_as(
        "SELECT c.relname::text, w.kind
         FROM pg_class c, (VALUES ('INSERT', 4), ('DELETE', 8), ('UPDATE', 16)) w(kind, bit)
         WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p')
           AND (c.relname = 'tenants'
                OR EXISTS (SELECT 1 FROM pg_attribute a
                           WHERE a.attrelid = c.oid AND a.attname = 'tenant_id'))
           AND CASE w.kind WHEN 'DELETE' THEN has_table_privilege('app_user', c.oid, 'DELETE')
                           ELSE has_any_column_privilege('app_user', c.oid, w.kind) END
           AND NOT EXISTS (
             SELECT 1 FROM pg_trigger t
             WHERE t.tgrelid = c.oid AND t.tgfoid = 'refuse_when_suspended'::regproc
               AND t.tgenabled = 'O' AND t.tgqual IS NULL
               -- Antes, uma vez por comando, e em qualquer coluna.
               AND t.tgtype & 2 = 2 AND t.tgtype & 1 = 0 AND t.tgtype & w.bit = w.bit
               AND (w.kind <> 'UPDATE' OR cardinality(t.tgattr::int2[]) = 0))
         ORDER BY 1, 2",
    )
    .fetch_all(&db.owner)
    .await
    .unwrap();
    let expected = [
        // Baixar um PDF e sair da empresa são registrados.
        ("audit_logs", "INSERT"),
        // Só `accepted_at` é barrado: sair cancela os convites de quem sai.
        ("tenant_invitations", "UPDATE"),
        ("tenant_memberships", "DELETE"),
        // Uma empresa que ainda não existe não está suspensa.
        ("tenants", "INSERT"),
    ]
    .map(|(table, kind)| (table.to_owned(), kind.to_owned()));
    assert_eq!(open, expected);
}

/// Uma gravação de cada tipo que a API faz, em todas as tabelas em que a empresa grava. `$1` é a
/// empresa e `$2`, uma pessoa que ainda não participa.
const WRITES: [&str; 23] = [
    "UPDATE tenants SET name = 'Nova' WHERE id = $1 AND $2::uuid IS NOT NULL",
    "UPDATE tenants SET proposal_terms = 'Novas' WHERE id = $1 AND $2::uuid IS NOT NULL",
    "UPDATE subscriptions SET plan_key = 'team' WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "INSERT INTO tenant_memberships (id, tenant_id, user_id, role_key)
     VALUES (gen_random_uuid(), $1, $2, 'viewer')",
    "UPDATE tenant_memberships SET role_key = 'sales'
     WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "INSERT INTO tenant_invitations
       (id, tenant_id, email, role_key, token_hash, invited_by, expires_at)
     VALUES (gen_random_uuid(), $1, 'nova-' || $2::text || '@teste.example', 'viewer',
             sha256(gen_random_uuid()::text::bytea), $2, now() + interval '7 days')",
    "UPDATE tenant_invitations SET accepted_at = now()
     WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "INSERT INTO customers (id, tenant_id, kind, name, search_text)
     SELECT gen_random_uuid(), $1, 'person', 'Novo', 'novo' WHERE $2::uuid IS NOT NULL",
    "UPDATE customers SET name = 'Novo' WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "DELETE FROM customer_contacts WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "UPDATE customer_contacts SET name = 'Novo' WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "INSERT INTO catalog_items (id, tenant_id, kind, name, unit, unit_price, search_text)
     SELECT gen_random_uuid(), $1, 'service', 'Novo', 'un', 10, 'novo' WHERE $2::uuid IS NOT NULL",
    "UPDATE catalog_items SET unit_price = 1 WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "DELETE FROM catalog_items WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "UPDATE budget_counters SET last_number = last_number + 1
     WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "INSERT INTO budgets (id, tenant_id, number, customer_id, title, search_text, created_by)
     SELECT gen_random_uuid(), $1, 2, id, 'Novo', 'novo', $2 FROM customers WHERE tenant_id = $1",
    "UPDATE budgets SET title = 'Novo' WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "DELETE FROM budget_items WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "INSERT INTO budget_events (id, tenant_id, budget_id, type, actor_user_id)
     SELECT gen_random_uuid(), $1, id, 'updated', $2 FROM budgets WHERE tenant_id = $1",
    "UPDATE proposals SET title = 'Nova' WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "INSERT INTO proposal_events (id, tenant_id, proposal_id, type, actor_user_id, ip_hash)
     SELECT gen_random_uuid(), $1, id, 'canceled', $2, sha256('ip') FROM proposals
     WHERE tenant_id = $1",
    "UPDATE tenant_logos SET image = sha256('nova') WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
    "DELETE FROM tenant_logos WHERE tenant_id = $1 AND $2::uuid IS NOT NULL",
];

/// Tenta cada gravação e desfaz. Devolve o código de erro de cada uma; vazio se mudou uma linha.
async fn attempt(db: &TestDb, tenant: Uuid) -> Vec<Option<String>> {
    let user = db.user().await;
    let mut codes = Vec::new();
    for sql in WRITES {
        let mut tx = db.context(Some(tenant), None).await;
        let result = sqlx::query(sql)
            .bind(tenant)
            .bind(user)
            .execute(&mut *tx)
            .await;
        if let Ok(done) = &result {
            assert_eq!(done.rows_affected(), 1, "{sql}");
        }
        codes.push(result.err().map(|error| sqlstate(&error).unwrap()));
    }
    codes
}

#[tokio::test]
async fn suspensa_recusa_cada_gravacao() {
    let db = TestDb::new().await;
    let tenant = company(&db).await;
    let all = |code: Option<&str>| vec![code.map(ToOwned::to_owned); WRITES.len()];
    assert_eq!(attempt(&db, tenant).await, all(None));
    db.suspend(tenant, "security").await;
    assert_eq!(attempt(&db, tenant).await, all(SUSPENDED));

    // Ler continua, e a administração ainda troca o plano dela.
    let mut tx = db.context(Some(tenant), None).await;
    let customers: i64 = sqlx::query_scalar("SELECT count(*) FROM customers")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(customers, 1);
    let changed = sqlx::query("UPDATE subscriptions SET plan_key = 'team' WHERE tenant_id = $1")
        .bind(tenant)
        .execute(&db.admin)
        .await
        .unwrap();
    assert_eq!(changed.rows_affected(), 1);

    db.reactivate(tenant).await;
    assert_eq!(attempt(&db, tenant).await, all(None));
}

#[tokio::test]
async fn a_outra_empresa_nao_sente() {
    let db = TestDb::new().await;
    let (suspended, other) = (company(&db).await, company(&db).await);
    db.suspend(suspended, "abuse").await;
    assert_eq!(attempt(&db, other).await, vec![None; WRITES.len()]);
}

#[tokio::test]
async fn suspensa_deixa_sair() {
    let db = TestDb::new().await;
    let (ana, bia) = (db.user().await, db.user().await);
    let tenant = db.tenant(ana).await;
    db.join(&tenant, bia, "admin").await;
    db.invite(&tenant, bia, &unique_email("caio"), "viewer")
        .await;
    db.suspend(tenant.id, "abuse").await;

    let mut tx = db.context(Some(tenant.id), None).await;
    for sql in [
        "SELECT 1 FROM tenants WHERE id = $1 AND $2::uuid IS NOT NULL FOR NO KEY UPDATE",
        "DELETE FROM tenant_memberships WHERE tenant_id = $1 AND user_id = $2",
        "UPDATE tenant_invitations SET revoked_at = now() WHERE tenant_id = $1 AND invited_by = $2",
        "INSERT INTO audit_logs (id, tenant_id, actor_user_id, action)
         VALUES (gen_random_uuid(), $1, $2, 'member.left')",
    ] {
        let done = sqlx::query(sql)
            .bind(tenant.id)
            .bind(bia)
            .execute(&mut *tx)
            .await
            .unwrap();
        assert_eq!(done.rows_affected(), 1, "{sql}");
    }
    tx.commit().await.unwrap();
}

async fn count(conn: &PgPool, sql: &'static str, id: Uuid) -> i64 {
    sqlx::query_scalar(sql)
        .bind(id)
        .fetch_one(conn)
        .await
        .unwrap()
}

/// Uma sessão comum e, se a pessoa administra, a da administração aberta a partir dela.
async fn sessions(db: &TestDb, user: Uuid) -> Uuid {
    let session = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO user_sessions
           (id, user_id, token_hash, idle_expires_at, absolute_expires_at, ip)
         VALUES ($1, $2, sha256($1::text::bytea), now() + interval '7 days',
                 now() + interval '30 days', '127.0.0.1')",
    )
    .bind(session)
    .bind(user)
    .execute(&db.app)
    .await
    .unwrap();
    session
}

async fn open_admin(conn: &mut PgConnection, user: Uuid, session: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO platform_sessions (token_hash, user_id, session_id)
         VALUES (sha256(gen_random_uuid()::text::bytea), $1, $2)",
    )
    .bind(user)
    .bind(session)
    .execute(conn)
    .await
    .map(drop)
}

#[tokio::test]
async fn sessao_some_com_a_comum_e_com_o_acesso() {
    const OPEN: &str = "SELECT count(*) FROM platform_sessions WHERE user_id = $1";
    let db = TestDb::new().await;
    let user = db.user().await;
    let mut admin = db.admin.acquire().await.unwrap();

    // Sem o acesso, ou sem a sessão comum, não nasce.
    let session = sessions(&db, user).await;
    let error = open_admin(&mut admin, user, session).await.unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"));
    db.grant_admin(user).await;
    let error = open_admin(&mut admin, user, Uuid::now_v7())
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"));

    open_admin(&mut admin, user, session).await.unwrap();
    assert_eq!(count(&db.admin, OPEN, user).await, 1);
    sqlx::query("DELETE FROM user_sessions WHERE id = $1")
        .bind(session)
        .execute(&db.app)
        .await
        .unwrap();
    assert_eq!(count(&db.admin, OPEN, user).await, 0);

    let session = sessions(&db, user).await;
    open_admin(&mut admin, user, session).await.unwrap();
    // Nem o próprio `app_admin` passa das 8 horas.
    let error = sqlx::query(
        "UPDATE platform_sessions SET expires_at = expires_at + interval '1 second'
         WHERE user_id = $1",
    )
    .bind(user)
    .execute(&mut *admin)
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23514"));
    // A conta de quem administra não some.
    let error = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user)
        .execute(&db.owner)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"));
    sqlx::query("DELETE FROM platform_admins WHERE user_id = $1")
        .bind(user)
        .execute(&db.owner)
        .await
        .unwrap();
    assert_eq!(count(&db.admin, OPEN, user).await, 0);
}

/// Quem tem o link de uma proposta não descobre se é a empresa que está suspensa: a regra existe
/// para a consulta que o barra.
#[tokio::test]
async fn link_so_mostra_a_suspensao_da_propria_proposta() {
    let db = TestDb::new().await;
    let tenants: [TestTenant; 2] = [
        db.tenant(db.user().await).await,
        db.tenant(db.user().await).await,
    ];
    for tenant in &tenants {
        db.fill_proposals(tenant, 1, "now()").await;
        db.suspend(tenant.id, "abuse").await;
    }
    let mut owner = db.as_owner(&tenants[0]).await;
    let hash: Vec<u8> = sqlx::query_scalar("SELECT link_hash FROM proposals")
        .fetch_one(&mut *owner)
        .await
        .unwrap();
    let mut tx = db.context(None, None).await;
    sqlx::query("SELECT set_config('app.token_hash', encode($1::bytea, 'hex'), true)")
        .bind(hash)
        .execute(&mut *tx)
        .await
        .unwrap();
    let seen: Vec<Uuid> = sqlx::query_scalar("SELECT tenant_id FROM tenant_blocks")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(seen, [tenants[0].id]);
}
