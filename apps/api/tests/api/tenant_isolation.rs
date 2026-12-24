//! O banco separa as empresas mesmo que o código erre. Tudo aqui fala direto com ele, como
//! `app_user`, sem passar pela API.
use crate::common::{TestDb, sqlstate};
use sqlx::AssertSqlSafe;
use uuid::Uuid;

const DENIED: Option<&str> = Some("42501");

/// Tabela com dados de empresa. Nos comandos, `$1` é a empresa e `$2` uma pessoa.
struct Case {
    table: &'static str,
    /// Coluna que diz de que empresa é a linha.
    tenant: &'static str,
    insert: &'static str,
    /// A mudança que um invasor tentaria.
    update: &'static str,
}

/// Toda tabela nova com dados de empresa entra aqui, na ordem em que as linhas podem ser criadas.
const CASES: [Case; 3] = [
    Case {
        table: "tenants",
        tenant: "id",
        insert: "INSERT INTO tenants (id, slug, name)
                 SELECT $1, 'teste-' || substr(md5($1::text), 1, 20), 'Teste'
                 WHERE $2::uuid IS NOT NULL",
        update: "UPDATE tenants SET name = 'Invadida' WHERE id = $1",
    },
    Case {
        table: "tenant_memberships",
        tenant: "tenant_id",
        insert: "INSERT INTO tenant_memberships (id, tenant_id, user_id, role_key)
                 VALUES (gen_random_uuid(), $1, $2, 'viewer')",
        update: "UPDATE tenant_memberships SET role_key = 'owner' WHERE tenant_id = $1",
    },
    Case {
        table: "audit_logs",
        tenant: "tenant_id",
        insert: "INSERT INTO audit_logs (id, tenant_id, actor_user_id, action)
                 VALUES (gen_random_uuid(), $1, $2, 'teste')",
        update: "UPDATE audit_logs SET action = 'invadida' WHERE tenant_id = $1",
    },
];

/// Empresa nova com uma linha em cada tabela.
async fn company(db: &TestDb) -> Uuid {
    let (id, user) = (Uuid::now_v7(), db.user().await);
    let mut tx = db.context(Some(id), None).await;
    for case in &CASES {
        sqlx::query(case.insert)
            .bind(id)
            .bind(user)
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
    id
}

/// Tudo o que o contexto desta empresa enxerga na tabela: de quem é cada linha e a linha inteira.
async fn visible(db: &TestDb, case: &Case, tenant: Option<Uuid>) -> Vec<(Uuid, String)> {
    let sql = format!("SELECT {}, t::text FROM {} t", case.tenant, case.table);
    let mut tx = db.context(tenant, None).await;
    sqlx::query_as(AssertSqlSafe(sql))
        .fetch_all(&mut *tx)
        .await
        .unwrap()
}

/// Executa e confere que nada mudou: ou nenhuma linha foi alcançada, ou o banco recusou.
async fn assert_harmless(db: &TestDb, context: (Option<Uuid>, Option<Uuid>), sql: &str, id: Uuid) {
    let mut tx = db.context(context.0, context.1).await;
    let result = sqlx::query(AssertSqlSafe(sql.to_owned()))
        .bind(id)
        .execute(&mut *tx)
        .await;
    match result {
        Ok(done) => {
            assert_eq!(done.rows_affected(), 0, "{sql}");
            tx.commit().await.unwrap();
        }
        Err(error) => assert_eq!(sqlstate(&error).as_deref(), DENIED, "{sql}"),
    }
}

#[tokio::test]
async fn toda_tabela_de_empresa_tem_caso_de_isolamento() {
    let db = TestDb::new().await;
    let found: Vec<String> = sqlx::query_scalar(
        r#"SELECT c.relname::text COLLATE "C"
           FROM pg_class c
           WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p')
             AND (c.relname = 'tenants'
                  OR EXISTS (SELECT 1 FROM pg_attribute a
                             WHERE a.attrelid = c.oid AND a.attname = 'tenant_id'))
           ORDER BY 1"#,
    )
    .fetch_all(&db.owner)
    .await
    .unwrap();
    let mut covered = CASES.map(|case| case.table);
    covered.sort_unstable();
    assert_eq!(found, covered);
}

#[tokio::test]
async fn empresa_nao_le_dados_de_outra() {
    let db = TestDb::new().await;
    let companies = [company(&db).await, company(&db).await];
    for case in &CASES {
        for id in companies {
            let rows = visible(&db, case, Some(id)).await;
            assert_eq!(rows.len(), 1, "{}: {rows:?}", case.table);
            assert_eq!(rows[0].0, id, "{}", case.table);
        }
    }
}

#[tokio::test]
async fn empresa_nao_insere_em_outra() {
    let db = TestDb::new().await;
    let (a, b, user) = (company(&db).await, company(&db).await, db.user().await);
    for case in &CASES {
        let mut tx = db.context(Some(a), None).await;
        let error = sqlx::query(case.insert)
            .bind(b)
            .bind(user)
            .execute(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), DENIED, "{}", case.table);
    }
}

#[tokio::test]
async fn empresa_nao_altera_nem_apaga_dados_de_outra() {
    let db = TestDb::new().await;
    let (a, b) = (company(&db).await, company(&db).await);
    for case in &CASES {
        let before = visible(&db, case, Some(b)).await;
        let delete = format!("DELETE FROM {} WHERE {} = $1", case.table, case.tenant);
        for sql in [case.update, &delete] {
            assert_harmless(&db, (Some(a), None), sql, b).await;
        }
        let after = visible(&db, case, Some(b)).await;
        assert_eq!(after, before, "{}", case.table);
    }
}

#[tokio::test]
async fn sem_contexto_nada_aparece() {
    let db = TestDb::new().await;
    company(&db).await;
    for case in &CASES {
        let rows = visible(&db, case, None).await;
        assert!(rows.is_empty(), "{}: {}", case.table, rows.len());
    }
}

#[tokio::test]
async fn contexto_de_pessoa_mostra_so_os_proprios_vinculos() {
    let db = TestDb::new().await;
    let (ana, bia) = (db.user().await, db.user().await);
    let (a, b) = (db.tenant(ana).await, db.tenant(bia).await);
    db.join(&b, ana, "viewer").await;

    let mut tx = db.context(None, Some(ana)).await;
    let memberships: Vec<(Uuid, Uuid)> =
        sqlx::query_as("SELECT tenant_id, user_id FROM tenant_memberships ORDER BY tenant_id")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
    assert_eq!(memberships, [(a.id, ana), (b.id, ana)]);
    let tenants: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM tenants ORDER BY id")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(tenants, [a.id, b.id]);
}

#[tokio::test]
async fn contexto_de_pessoa_nao_escreve() {
    let db = TestDb::new().await;
    let (ana, bia) = (db.user().await, db.user().await);
    let tenant = db.tenant(ana).await;
    for case in &CASES {
        let mut tx = db.context(None, Some(ana)).await;
        let error = sqlx::query(case.insert)
            .bind(tenant.id)
            .bind(bia)
            .execute(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), DENIED, "{}", case.table);
        drop(tx);
        assert_harmless(&db, (None, Some(ana)), case.update, tenant.id).await;
    }
}

#[tokio::test]
async fn endereco_da_empresa_nao_muda() {
    let db = TestDb::new().await;
    let tenant = db.tenant(db.user().await).await;
    let mut tx = db.context(Some(tenant.id), None).await;
    let error = sqlx::query("UPDATE tenants SET slug = 'outro-endereco' WHERE id = $1")
        .bind(tenant.id)
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), DENIED);
}

/// Mudar função e remover pessoas chega com o código do bloco 3. Até lá, nem dentro da própria
/// empresa o banco aceita.
#[tokio::test]
async fn vinculo_nao_muda_nem_some() {
    let db = TestDb::new().await;
    let tenant = db.tenant(db.user().await).await;
    for sql in [
        "UPDATE tenant_memberships SET role_key = 'viewer' WHERE tenant_id = $1",
        "DELETE FROM tenant_memberships WHERE tenant_id = $1",
    ] {
        let mut tx = db.context(Some(tenant.id), None).await;
        let error = sqlx::query(sql)
            .bind(tenant.id)
            .execute(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), DENIED, "{sql}");
    }
}

#[tokio::test]
async fn endereco_segue_o_formato() {
    let db = TestDb::new().await;
    let long = "a".repeat(51);
    for slug in ["ab", "Ab-c", "a--b", "-abc", "abc-", "ação", &long] {
        let id = Uuid::now_v7();
        let mut tx = db.context(Some(id), None).await;
        let error = sqlx::query("INSERT INTO tenants (id, slug, name) VALUES ($1, $2, 'Teste')")
            .bind(id)
            .bind(slug)
            .execute(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some("23514"), "{slug}");
    }
}

#[tokio::test]
async fn pessoa_tem_um_vinculo_por_empresa() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    let mut tx = db.context(Some(tenant.id), None).await;
    let error = sqlx::query(
        "INSERT INTO tenant_memberships (id, tenant_id, user_id, role_key)
         VALUES (gen_random_uuid(), $1, $2, 'viewer')",
    )
    .bind(tenant.id)
    .bind(ana)
    .execute(&mut *tx)
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23505"));
}

#[tokio::test]
async fn apagar_empresa_limpa_a_ultima_usada() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    sqlx::query("UPDATE users SET last_tenant_id = $2 WHERE id = $1")
        .bind(ana)
        .bind(tenant.id)
        .execute(&db.app)
        .await
        .unwrap();

    let mut tx = db.as_owner(&tenant).await;
    let deleted = sqlx::query("DELETE FROM tenants WHERE id = $1")
        .bind(tenant.id)
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(deleted.rows_affected(), 1);
    let members: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant_memberships")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(members, 0);
    tx.commit().await.unwrap();

    let last: Option<Uuid> = sqlx::query_scalar("SELECT last_tenant_id FROM users WHERE id = $1")
        .bind(ana)
        .fetch_one(&db.app)
        .await
        .unwrap();
    assert_eq!(last, None);
}

#[tokio::test]
async fn catalogo_so_pode_ser_lido() {
    let db = TestDb::new().await;
    for (table, column) in [
        ("roles", "key"),
        ("permissions", "key"),
        ("role_permissions", "role_key"),
    ] {
        let rows: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .fetch_one(&db.app)
            .await
            .unwrap();
        assert!(rows > 0, "{table}");
        for sql in [
            format!("INSERT INTO {table} SELECT * FROM {table}"),
            format!("UPDATE {table} SET {column} = {column}"),
            format!("DELETE FROM {table}"),
        ] {
            let error = sqlx::query(AssertSqlSafe(sql.clone()))
                .execute(&db.app)
                .await
                .unwrap_err();
            assert_eq!(sqlstate(&error).as_deref(), DENIED, "{sql}");
        }
    }
}
