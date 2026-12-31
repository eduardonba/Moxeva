//! O comando que dá e tira o acesso à administração do Moxeva.
use api::modules::platform::command::{CommandError, grant, list, revoke};
use uuid::Uuid;

use crate::common::{TestDb, options, prepared_pool, unique_email};

/// O que a administração registrou sobre a pessoa, e quem fez.
async fn recorded(db: &TestDb, user: Uuid) -> Vec<(String, Option<Uuid>)> {
    sqlx::query_as(
        "SELECT action, actor_user_id FROM audit_logs
         WHERE entity_type = 'user' AND entity_id = $1 ORDER BY id",
    )
    .bind(user)
    .fetch_all(&db.admin)
    .await
    .unwrap()
}

async fn is_admin(db: &TestDb, user: Uuid) -> bool {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM platform_admins WHERE user_id = $1)")
        .bind(user)
        .fetch_one(&db.admin)
        .await
        .unwrap()
}

#[tokio::test]
async fn comando_da_e_tira() {
    let db = TestDb::new().await;
    let (user, email) = db.person("Dona do Moxeva").await;
    let event = |action: &str| (format!("platform.{action}"), None);

    // Repetir responde bem e não registra de novo.
    assert!(
        grant(&db.owner, &format!(" {} ", email.to_uppercase()))
            .await
            .unwrap()
    );
    assert!(!grant(&db.owner, &email).await.unwrap());
    assert!(is_admin(&db, user).await);
    assert_eq!(recorded(&db, user).await, [event("admin_granted")]);
    let listed = list(&db.owner).await.unwrap();
    let mine = listed.iter().find(|admin| admin.email == email).unwrap();
    assert_eq!(mine.name, "Dona do Moxeva");
    assert_eq!(mine.since.len(), "31/12/2026 12:00".len(), "{mine:?}");

    assert!(revoke(&db.owner, &email).await.unwrap());
    assert!(!revoke(&db.owner, &email).await.unwrap());
    assert!(!is_admin(&db, user).await);
    assert_eq!(
        recorded(&db, user).await,
        [event("admin_granted"), event("admin_revoked")]
    );
    let listed = list(&db.owner).await.unwrap();
    assert!(listed.iter().all(|admin| admin.email != email));
}

#[tokio::test]
async fn comando_pede_conta_existente() {
    let db = TestDb::new().await;
    let email = unique_email("ninguem");
    for result in [
        grant(&db.owner, &email).await,
        revoke(&db.owner, &email).await,
    ] {
        let error = result.unwrap_err();
        assert!(matches!(error, CommandError::NoAccount(_)), "{error:?}");
        assert!(error.to_string().contains(&email), "{error}");
    }
}

#[tokio::test]
async fn sem_registro_nao_ha_acesso() {
    let db = TestDb::new().await;
    db.break_audit().await;
    let broken = prepared_pool(options(), 1, "SET search_path = sem_auditoria, public");
    let (user, email) = db.person("Ana").await;

    grant(&broken, &email).await.unwrap_err();
    assert!(!is_admin(&db, user).await);
    db.grant_admin(user).await;
    revoke(&broken, &email).await.unwrap_err();
    assert!(is_admin(&db, user).await);
    assert_eq!(recorded(&db, user).await, []);
}
