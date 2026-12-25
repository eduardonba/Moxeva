//! Regras garantidas pelo próprio banco para clientes, contatos e catálogo.
use crate::common::{TestDb, sqlstate};
use sqlx::{AssertSqlSafe, Postgres, Transaction};
use uuid::Uuid;

const TABLES: [&str; 3] = ["customers", "customer_contacts", "catalog_items"];

async fn insert_customer(
    tx: &mut Transaction<'static, Postgres>,
    tenant: Uuid,
    kind: &str,
    document: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO customers (id, tenant_id, kind, name, document, search_text)
         VALUES ($1, $2, $3, 'Cliente', $4, 'cliente')",
    )
    .bind(id)
    .bind(tenant)
    .bind(kind)
    .bind(document)
    .execute(&mut **tx)
    .await?;
    Ok(id)
}

#[tokio::test]
async fn contato_so_aponta_para_cliente_da_empresa() {
    let db = TestDb::new().await;
    let ana = db.user().await;
    let (own, other) = (db.tenant(ana).await, db.tenant(ana).await);
    let mut tx = db.context(Some(other.id), None).await;
    let theirs = insert_customer(&mut tx, other.id, "person", None)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let mut tx = db.context(Some(own.id), None).await;
    let mine = insert_customer(&mut tx, own.id, "person", None)
        .await
        .unwrap();
    let insert = "INSERT INTO customer_contacts (id, tenant_id, customer_id, name)
                  VALUES (gen_random_uuid(), $1, $2, 'Contato')";
    sqlx::query(insert)
        .bind(own.id)
        .bind(mine)
        .execute(&mut *tx)
        .await
        .unwrap();
    let error = sqlx::query(insert)
        .bind(own.id)
        .bind(theirs)
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some("23503"));
}

#[tokio::test]
async fn cadastro_nao_muda_de_empresa() {
    let db = TestDb::new().await;
    let tenant = db.tenant(db.user().await).await;
    let fixed = [
        ("id", TABLES.as_slice()),
        ("tenant_id", TABLES.as_slice()),
        ("customer_id", &["customer_contacts"]),
    ];
    for (column, tables) in fixed {
        for table in tables {
            let mut tx = db.context(Some(tenant.id), None).await;
            let sql = format!("UPDATE {table} SET {column} = {column}");
            let error = sqlx::query(AssertSqlSafe(sql))
                .execute(&mut *tx)
                .await
                .unwrap_err();
            assert_eq!(
                sqlstate(&error).as_deref(),
                Some("42501"),
                "{table}.{column}"
            );
        }
    }
}

#[tokio::test]
async fn documento_combina_com_o_tipo() {
    let db = TestDb::new().await;
    let tenant = db.tenant(db.user().await).await;
    for (kind, document, accepted) in [
        ("person", Some("52998224725"), true),
        ("company", Some("12ABC34501DE35"), true),
        ("person", None, true),
        ("company", None, true),
        ("company", Some("52998224725"), false),
        ("person", Some("12ABC34501DE35"), false),
        ("person", Some("529.982.247-25"), false),
        ("company", Some("12abc34501de35"), false),
    ] {
        let mut tx = db.context(Some(tenant.id), None).await;
        let result = insert_customer(&mut tx, tenant.id, kind, document).await;
        let state = result.err().and_then(|error| sqlstate(&error));
        let expected = (!accepted).then_some("23514");
        assert_eq!(state.as_deref(), expected, "{kind} {document:?}");
    }
}

/// O maior texto que a API grava tem que caber no índice, que recusa linhas grandes.
#[tokio::test]
async fn texto_de_busca_no_limite_cabe_no_indice() {
    let db = TestDb::new().await;
    let tenant = db.tenant(db.user().await).await;
    // Sílabas coreanas triplicam de tamanho ao separar os acentos. Variadas, porque o banco
    // comprime o que se repete.
    let varied = |count: u32| -> String {
        (0..count)
            .filter_map(|n| char::from_u32(0xAC00 + n * 397 % 11_172))
            .collect()
    };
    let name = varied(120);
    let email = format!("{}@x.com", varied(248));
    let text = api::shared::search::text(&name, &[Some(email.as_str())]);
    assert!(text.len() > 1900, "{}", text.len());
    let mut tx = db.context(Some(tenant.id), None).await;
    for table in ["customers", "catalog_items"] {
        let (columns, values) = match table {
            "customers" => ("kind", "'person'"),
            _ => ("kind, unit, unit_price", "'product', 'un', 1"),
        };
        let sql = format!(
            "INSERT INTO {table} (id, tenant_id, name, search_text, {columns})
             VALUES (gen_random_uuid(), $1, 'x', $2, {values})"
        );
        sqlx::query(AssertSqlSafe(sql))
            .bind(tenant.id)
            .bind(&text)
            .execute(&mut *tx)
            .await
            .unwrap();
    }
}
