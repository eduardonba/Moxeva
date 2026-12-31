//! O banco separa as empresas mesmo que o código erre. Tudo aqui fala direto com ele, como
//! `app_user`, sem passar pela API.
use crate::common::{TestDb, sqlstate, unique_email};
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

/// Só a administração grava, então os casos abaixo não servem:
/// `empresa_so_le_a_propria_suspensao`.
const ADMIN_ONLY: &str = "tenant_blocks";

/// Toda tabela nova com dados de empresa entra aqui, na ordem em que as linhas podem ser criadas.
const CASES: [Case; 15] = [
    Case {
        table: "tenants",
        tenant: "id",
        insert: "INSERT INTO tenants (id, slug, name)
                 SELECT $1, 'teste-' || substr(md5($1::text), 1, 20), 'Teste'
                 WHERE $2::uuid IS NOT NULL",
        update: "UPDATE tenants SET name = 'Invadida' WHERE id = $1",
    },
    Case {
        // Já nasce com a empresa. A recusa por ser de outra vem antes da repetição.
        table: "subscriptions",
        tenant: "tenant_id",
        insert: "INSERT INTO subscriptions (tenant_id)
                 SELECT $1 WHERE $2::uuid IS NOT NULL
                 ON CONFLICT DO NOTHING",
        update: "UPDATE subscriptions SET plan_key = 'team' WHERE tenant_id = $1",
    },
    Case {
        table: "tenant_memberships",
        tenant: "tenant_id",
        insert: "INSERT INTO tenant_memberships (id, tenant_id, user_id, role_key)
                 VALUES (gen_random_uuid(), $1, $2, 'viewer')",
        update: "UPDATE tenant_memberships SET role_key = 'owner' WHERE tenant_id = $1",
    },
    Case {
        table: "tenant_invitations",
        tenant: "tenant_id",
        insert: "INSERT INTO tenant_invitations
                   (id, tenant_id, email, role_key, token_hash, invited_by, expires_at)
                 VALUES (gen_random_uuid(), $1, $2::text || '@teste.example', 'viewer',
                         sha256(gen_random_uuid()::text::bytea), $2, now() + interval '7 days')",
        update: "UPDATE tenant_invitations SET revoked_at = now() WHERE tenant_id = $1",
    },
    Case {
        table: "customers",
        tenant: "tenant_id",
        insert: "INSERT INTO customers (id, tenant_id, kind, name, search_text)
                 SELECT gen_random_uuid(), $1, 'person', 'Cliente', 'cliente'
                 WHERE $2::uuid IS NOT NULL",
        update: "UPDATE customers SET name = 'Invadido' WHERE tenant_id = $1",
    },
    Case {
        table: "customer_contacts",
        tenant: "tenant_id",
        insert: "INSERT INTO customer_contacts (id, tenant_id, customer_id, name)
                 SELECT gen_random_uuid(), $1,
                        (SELECT id FROM customers WHERE tenant_id = $1 LIMIT 1), 'Contato'
                 WHERE $2::uuid IS NOT NULL",
        update: "UPDATE customer_contacts SET name = 'Invadido' WHERE tenant_id = $1",
    },
    Case {
        table: "catalog_items",
        tenant: "tenant_id",
        insert: "INSERT INTO catalog_items
                   (id, tenant_id, kind, name, unit, unit_price, search_text)
                 SELECT gen_random_uuid(), $1, 'service', 'Item', 'un', 10, 'item'
                 WHERE $2::uuid IS NOT NULL",
        update: "UPDATE catalog_items SET unit_price = 0 WHERE tenant_id = $1",
    },
    Case {
        table: "budget_counters",
        tenant: "tenant_id",
        insert: "INSERT INTO budget_counters (tenant_id, last_number)
                 SELECT $1, 1 WHERE $2::uuid IS NOT NULL",
        update: "UPDATE budget_counters SET last_number = 999 WHERE tenant_id = $1",
    },
    Case {
        table: "budgets",
        tenant: "tenant_id",
        insert: "INSERT INTO budgets
                   (id, tenant_id, number, customer_id, title, search_text, created_by)
                 SELECT gen_random_uuid(), $1, 1,
                        coalesce((SELECT id FROM customers WHERE tenant_id = $1 LIMIT 1),
                                 gen_random_uuid()), 'Título', 'titulo', $2",
        update: "UPDATE budgets SET title = 'Invadido' WHERE tenant_id = $1",
    },
    Case {
        table: "budget_items",
        tenant: "tenant_id",
        insert: "INSERT INTO budget_items
                   (id, tenant_id, budget_id, position, name, unit, quantity, unit_price,
                    line_total)
                 SELECT gen_random_uuid(), $1,
                        coalesce((SELECT id FROM budgets WHERE tenant_id = $1 LIMIT 1),
                                 gen_random_uuid()), 1, 'Item', 'un', 1, 10, 10
                 WHERE $2::uuid IS NOT NULL",
        update: "DELETE FROM budget_items WHERE tenant_id = $1",
    },
    Case {
        table: "budget_events",
        tenant: "tenant_id",
        insert: "INSERT INTO budget_events (id, tenant_id, budget_id, type, actor_user_id)
                 SELECT gen_random_uuid(), $1,
                        coalesce((SELECT id FROM budgets WHERE tenant_id = $1 LIMIT 1),
                                 gen_random_uuid()), 'created', $2",
        update: "UPDATE budget_events SET type = 'archived' WHERE tenant_id = $1",
    },
    Case {
        table: "proposals",
        tenant: "tenant_id",
        insert: "INSERT INTO proposals (id, tenant_id, budget_id, version, title, created_by)
                 SELECT gen_random_uuid(), $1,
                        coalesce((SELECT id FROM budgets WHERE tenant_id = $1 LIMIT 1),
                                 gen_random_uuid()), 1, 'Título', $2",
        update: "UPDATE proposals SET title = 'Invadida' WHERE tenant_id = $1",
    },
    Case {
        table: "proposal_events",
        tenant: "tenant_id",
        insert: "INSERT INTO proposal_events
                   (id, tenant_id, proposal_id, type, actor_user_id, ip_hash)
                 SELECT gen_random_uuid(), $1,
                        coalesce((SELECT id FROM proposals WHERE tenant_id = $1 LIMIT 1),
                                 gen_random_uuid()), 'sent', $2, sha256('ip')",
        update: "UPDATE proposal_events SET type = 'canceled' WHERE tenant_id = $1",
    },
    Case {
        table: "tenant_logos",
        tenant: "tenant_id",
        insert: "INSERT INTO tenant_logos (tenant_id, image)
                 SELECT $1, sha256('logo') WHERE $2::uuid IS NOT NULL",
        update: "UPDATE tenant_logos SET image = sha256('invadida') WHERE tenant_id = $1",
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
pub async fn company(db: &TestDb) -> Uuid {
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
    let mut covered = CASES.map(|case| case.table).to_vec();
    covered.push(ADMIN_ONLY);
    covered.sort_unstable();
    assert_eq!(found, covered);
}

/// De dentro da empresa e na lista de quem participa. Mudar ou tirar, ninguém daqui consegue.
#[tokio::test]
async fn empresa_so_le_a_propria_suspensao() {
    let db = TestDb::new().await;
    let (ana, bia) = (db.user().await, db.user().await);
    let (own, other) = (db.tenant(ana).await, db.tenant(bia).await);
    for tenant in [&own, &other] {
        db.suspend(tenant.id, "abuse").await;
    }
    for (context, expected) in [
        ((Some(own.id), None), vec![own.id]),
        ((Some(other.id), None), vec![other.id]),
        ((None, Some(ana)), vec![own.id]),
        ((None, None), vec![]),
    ] {
        let mut tx = db.context(context.0, context.1).await;
        let seen: Vec<Uuid> = sqlx::query_scalar("SELECT tenant_id FROM tenant_blocks")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        assert_eq!(seen, expected, "{context:?}");
        drop(tx);
        for sql in [
            "INSERT INTO tenant_blocks (tenant_id, kind, reason) VALUES ($1, 'suspended', 'other')",
            "UPDATE tenant_blocks SET reason = 'other' WHERE tenant_id = $1",
            "DELETE FROM tenant_blocks WHERE tenant_id = $1",
        ] {
            let mut tx = db.context(context.0, context.1).await;
            let error = sqlx::query(sql)
                .bind(own.id)
                .execute(&mut *tx)
                .await
                .unwrap_err();
            assert_eq!(sqlstate(&error).as_deref(), DENIED, "{context:?} {sql}");
        }
    }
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

#[tokio::test]
async fn vinculo_so_muda_de_funcao() {
    let db = TestDb::new().await;
    let (ana, bia) = (db.user().await, db.user().await);
    let (own, other) = (db.tenant(ana).await, db.tenant(bia).await);
    let mut tx = db.context(Some(own.id), None).await;
    for sql in [
        "UPDATE tenant_memberships SET role_key = 'viewer' WHERE tenant_id = $1",
        "DELETE FROM tenant_memberships WHERE tenant_id = $1",
    ] {
        for (tenant, changed) in [(other.id, 0), (own.id, 1)] {
            let done = sqlx::query(sql)
                .bind(tenant)
                .execute(&mut *tx)
                .await
                .unwrap();
            assert_eq!(done.rows_affected(), changed, "{sql}");
        }
    }
    drop(tx);

    // Trocar a pessoa ou a empresa do vínculo seria entrar no lugar de alguém.
    for sql in [
        "UPDATE tenant_memberships SET user_id = $1",
        "UPDATE tenant_memberships SET tenant_id = $1",
    ] {
        let mut tx = db.context(Some(own.id), None).await;
        let error = sqlx::query(sql)
            .bind(bia)
            .execute(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), DENIED, "{sql}");
    }
}

#[tokio::test]
async fn link_mostra_so_o_proprio_convite() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let (a, b) = (db.tenant(ana).await, db.tenant(ana).await);
    let email = unique_email("convidada");
    let (id, token) = db.invite(&a, ana, &email, "viewer").await;
    db.invite(&a, ana, &unique_email("outra"), "viewer").await;
    db.invite(&b, ana, &email, "viewer").await;

    let mut tx = db.token_context(&token).await;
    let visible: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM tenant_invitations")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(visible, [id]);
    for table in ["tenants", "tenant_memberships", "customers", "audit_logs"] {
        let rows: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(rows, 0, "{table}");
    }
}

#[tokio::test]
async fn contexto_de_link_nao_escreve() {
    let db = TestDb::new().await;
    let (ana, bia) = (db.user().await, db.user().await);
    let tenant = db.tenant(ana).await;
    let (id, token) = db
        .invite(&tenant, ana, &unique_email("bia"), "viewer")
        .await;

    let mut tx = db.token_context(&token).await;
    let done = sqlx::query("UPDATE tenant_invitations SET accepted_at = now() WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 0);
    drop(tx);

    for case in &CASES {
        let mut tx = db.token_context(&token).await;
        let error = sqlx::query(case.insert)
            .bind(tenant.id)
            .bind(bia)
            .execute(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), DENIED, "{}", case.table);
    }
}

/// Depois de enviado, o convite só pode ser aceito ou cancelado.
#[tokio::test]
async fn convite_nao_muda_de_dono_nem_some() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    db.invite(&tenant, ana, &unique_email("bia"), "viewer")
        .await;
    for sql in [
        "UPDATE tenant_invitations SET email = 'x@teste.example'",
        "UPDATE tenant_invitations SET role_key = 'owner'",
        "UPDATE tenant_invitations SET token_hash = sha256('x')",
        "UPDATE tenant_invitations SET expires_at = now() + interval '1 year'",
        "UPDATE tenant_invitations SET invited_by = invited_by",
        "DELETE FROM tenant_invitations",
    ] {
        let mut tx = db.context(Some(tenant.id), None).await;
        let error = sqlx::query(sql).execute(&mut *tx).await.unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), DENIED, "{sql}");
    }
}

#[tokio::test]
async fn um_convite_em_aberto_por_email() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    let email = unique_email("bia");
    let (first, _) = db.invite(&tenant, ana, &email, "viewer").await;

    let again = "INSERT INTO tenant_invitations
                   (id, tenant_id, email, role_key, token_hash, invited_by, expires_at)
                 VALUES (gen_random_uuid(), $1, $2::text::citext, 'viewer',
                         sha256(gen_random_uuid()::text::bytea), $3, now() + interval '7 days')";
    let mut tx = db.context(Some(tenant.id), None).await;
    let error = sqlx::query(again)
        .bind(tenant.id)
        .bind(email.to_uppercase())
        .bind(ana)
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23505"));
    drop(tx);

    let mut tx = db.context(Some(tenant.id), None).await;
    sqlx::query("UPDATE tenant_invitations SET revoked_at = now() WHERE id = $1")
        .bind(first)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    db.invite(&tenant, ana, &email.to_uppercase(), "viewer")
        .await;
}

#[tokio::test]
async fn convite_aceito_nao_pode_ser_cancelado() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let tenant = db.tenant(ana).await;
    db.invite(&tenant, ana, &unique_email("bia"), "viewer")
        .await;
    let mut tx = db.context(Some(tenant.id), None).await;
    sqlx::query("UPDATE tenant_invitations SET accepted_at = now()")
        .execute(&mut *tx)
        .await
        .unwrap();
    let error = sqlx::query("UPDATE tenant_invitations SET revoked_at = now()")
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23514"));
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
