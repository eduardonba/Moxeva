//! Convidar, reenviar e cancelar: quem pode, o que chega por e-mail e o que nunca sai da API.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{
    TestDb, TestTenant,
    app::{PASSWORD, Person, Reply, TestApp},
    unique_email,
};

fn path(tenant: &TestTenant) -> String {
    format!("/v1/t/{}/invitations", tenant.slug)
}

async fn invite(app: &TestApp, by: &Person, tenant: &TestTenant, email: &str, role: &str) -> Reply {
    app.post(&path(tenant), json!({ "email": email, "role": role }))
        .session(&by.session)
        .await
}

async fn list(app: &TestApp, by: &Person, tenant: &TestTenant) -> Reply {
    app.get(&path(tenant)).session(&by.session).await
}

async fn resend(app: &TestApp, by: &Person, tenant: &TestTenant, id: Uuid) -> Reply {
    app.call(Method::POST, &format!("{}/{id}/resend", path(tenant)), None)
        .session(&by.session)
        .await
}

async fn cancel(app: &TestApp, by: &Person, tenant: &TestTenant, id: Uuid) -> Reply {
    app.call(Method::DELETE, &format!("{}/{id}", path(tenant)), None)
        .session(&by.session)
        .await
}

fn id_of(reply: &Reply) -> Uuid {
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
    reply.body["id"].as_str().unwrap().parse().unwrap()
}

/// Tudo o que a auditoria guardou da empresa, em texto.
async fn audit_dump(db: &TestDb, tenant: &TestTenant) -> String {
    sqlx::query_scalar(
        "SELECT coalesce(string_agg(a::text, '|'), '') FROM audit_logs a WHERE tenant_id = $1",
    )
    .bind(tenant.id)
    .fetch_one(&db.owner)
    .await
    .unwrap()
}

/// O texto em hexadecimal, como o banco mostra um valor binário.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[tokio::test]
async fn convite_chega_por_email_e_nao_na_resposta() {
    let app = TestApp::new().await;
    let (ana, _) = app.db.person("Ana Lima").await;
    let tenant = app.db.tenant_named(ana, "Ateliê & Cia").await;
    let session = app.session_for(ana).await;
    let email = unique_email("bia");
    let created = app
        .post(&path(&tenant), json!({ "email": email, "role": "sales" }))
        .session(&session)
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{:?}", created.body);
    assert_eq!(created.body["email"], email);
    assert_eq!(created.body["role"], "sales");
    assert_eq!(created.body["invited_by"], "Ana Lima");
    assert_eq!(created.body["expired"], false);
    assert_eq!(created.body["manageable"], true);

    let mails = app.mails(&email).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].kind, "invitation");
    let token = app.last_link(&email).await;
    let link = format!("/convite?token={token}");
    for part in ["Ateliê & Cia", "Ana Lima", "Vendas", "7 dias", &link] {
        assert!(mails[0].text.contains(part), "{part}: {}", mails[0].text);
    }

    // O link só existe no e-mail: com ele, quem convida criaria uma conta no nome de outra pessoa.
    let hash = hex(&api::shared::token::Token::parse(&token).unwrap().hash());
    let listed = app.get(&path(&tenant)).session(&session).await;
    assert_eq!(listed.body, json!([created.body]));
    let audit = audit_dump(&app.db, &tenant).await;
    assert!(audit.contains("invitation.created"), "{audit}");
    for reply in [&created, &listed] {
        for secret in [&token, &hash] {
            assert!(!reply.text.contains(secret.as_str()));
            assert!(!format!("{:?}", reply.headers).contains(secret.as_str()));
        }
    }
    for secret in [&token, &hash, &email] {
        assert!(!audit.contains(secret.as_str()));
    }
}

#[tokio::test]
async fn funcao_do_convite_segue_as_regras() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    let email = unique_email("bia");
    let reply = invite(&app, &admin, &tenant, &email, "owner").await;
    assert_eq!(reply.problem(), (403, "forbidden"));
    assert!(app.mails(&email).await.is_empty());
    assert!(app.db.open_invitations(&tenant).await.is_empty());

    let reply = invite(&app, &owner, &tenant, &email, "owner").await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
}

#[tokio::test]
async fn convidar_de_novo_substitui() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let email = unique_email("bia");
    let first = id_of(&invite(&app, &owner, &tenant, &email, "viewer").await);
    let typed = format!(" {} ", email.to_uppercase());
    let again = invite(&app, &owner, &tenant, &typed, "sales").await;
    let second = id_of(&again);
    assert_ne!(first, second);
    assert_eq!(again.body["email"], email);
    assert_eq!(app.db.open_invitations(&tenant).await, [second]);

    assert_eq!(app.mails(&email).await.len(), 2);
    let actions: Vec<String> = app
        .db
        .events(tenant.id)
        .await
        .into_iter()
        .map(|(action, ..)| action)
        .collect();
    assert_eq!(actions, ["invitation.created", "invitation.resent"]);
}

#[tokio::test]
async fn administrador_nao_mexe_em_convite_de_dono() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    let email = unique_email("socia");
    let id = id_of(&invite(&app, &owner, &tenant, &email, "owner").await);
    let listed = list(&app, &admin, &tenant).await;
    assert_eq!(listed.body[0]["manageable"], false);

    for reply in [
        invite(&app, &admin, &tenant, &email, "viewer").await,
        resend(&app, &admin, &tenant, id).await,
        cancel(&app, &admin, &tenant, id).await,
    ] {
        assert_eq!(reply.problem(), (403, "forbidden"));
    }
    assert_eq!(app.db.open_invitations(&tenant).await, [id]);
    assert_eq!(app.mails(&email).await.len(), 1);
}

#[tokio::test]
async fn quem_ja_participa_nao_e_convidado() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let bia = app.joins(&tenant, "viewer").await;
    let typed = bia.email.to_uppercase();
    let reply = invite(&app, &owner, &tenant, &typed, "sales").await;
    assert_eq!(reply.problem(), (422, "validation"));
    assert_eq!(reply.field_errors()["email"], "already_member");
    assert!(app.mails(&bia.email).await.is_empty());
}

#[tokio::test]
async fn email_com_ou_sem_conta_recebe_igual() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (existing, new) = (unique_email("existe"), unique_email("nova"));
    app.create_user(&existing, PASSWORD).await;
    let mut replies = Vec::new();
    for email in [&existing, &new] {
        let mut reply = invite(&app, &owner, &tenant, email, "viewer").await;
        assert_eq!(app.mails(email).await[0].kind, "invitation");
        // O que muda entre dois convites quaisquer não conta.
        for field in ["id", "email", "expires_at"] {
            assert!(reply.body[field].is_string(), "{:?}", reply.body);
            reply.body[field] = Value::Null;
        }
        reply.text = reply.body.to_string();
        replies.push(reply.fingerprint());
    }
    assert_eq!(replies[0], replies[1]);
}

#[tokio::test]
async fn reenviar_troca_o_link_e_o_prazo() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    let email = unique_email("bia");
    let old = id_of(&invite(&app, &owner, &tenant, &email, "viewer").await);
    let old_link = app.last_link(&email).await;
    let mut tx = app.db.as_owner(&tenant).await;
    sqlx::query("UPDATE tenant_invitations SET expires_at = now() - interval '1 day'")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    // Vencido, ele continua na lista até alguém decidir.
    let listed = list(&app, &admin, &tenant).await;
    assert_eq!(listed.body[0]["expired"], true, "{:?}", listed.body);
    assert_eq!(listed.body[0]["invited_by"], "owner");

    let reply = resend(&app, &admin, &tenant, old).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_ne!(app.last_link(&email).await, old_link);
    let listed = list(&app, &admin, &tenant).await;
    assert_eq!(listed.body.as_array().unwrap().len(), 1);
    assert_eq!(listed.body[0]["expired"], false);
    assert_eq!(listed.body[0]["role"], "viewer");
    assert_eq!(listed.body[0]["invited_by"], "admin");
    let mut tx = app.db.context(Some(tenant.id), None).await;
    let (days, revoked): (f64, bool) = sqlx::query_as(
        "SELECT (extract(epoch FROM max(expires_at) - now()) / 86400)::float8,
                bool_or(id = $1 AND revoked_at IS NOT NULL)
         FROM tenant_invitations",
    )
    .bind(old)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert!((6.9..=7.0).contains(&days), "{days}");
    assert!(revoked);

    // O convite antigo já foi substituído.
    let reply = resend(&app, &admin, &tenant, old).await;
    assert_eq!(reply.problem(), (404, "not-found"));
}

#[tokio::test]
async fn cancelar_e_definitivo() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let id = id_of(&invite(&app, &owner, &tenant, &unique_email("bia"), "viewer").await);
    let reply = cancel(&app, &owner, &tenant, id).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(list(&app, &owner, &tenant).await.body, json!([]));
    for reply in [
        cancel(&app, &owner, &tenant, id).await,
        resend(&app, &owner, &tenant, id).await,
    ] {
        assert_eq!(reply.problem(), (404, "not-found"));
    }
}

#[tokio::test]
async fn convite_de_outra_empresa_nao_existe() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (other, stranger) = app.founded().await;
    let (id, _) = app
        .db
        .invite(&other, stranger.user, &unique_email("bia"), "viewer")
        .await;
    assert_eq!(list(&app, &owner, &tenant).await.body, json!([]));
    for reply in [
        cancel(&app, &owner, &tenant, id).await,
        resend(&app, &owner, &tenant, id).await,
    ] {
        assert_eq!(reply.problem(), (404, "not-found"));
    }
    assert_eq!(app.db.open_invitations(&other).await, [id]);
}

#[tokio::test]
async fn cada_acao_e_auditada() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let email = unique_email("bia");
    let first = id_of(&invite(&app, &owner, &tenant, &email, "sales").await);
    resend(&app, &owner, &tenant, first).await;
    let [second] = app.db.open_invitations(&tenant).await[..] else {
        panic!("um convite só");
    };
    cancel(&app, &owner, &tenant, second).await;

    let event = |action: &str| {
        (
            action.to_owned(),
            Some(owner.user),
            json!({ "role": "sales" }),
        )
    };
    assert_eq!(
        app.db.events(tenant.id).await,
        [
            event("invitation.created"),
            event("invitation.resent"),
            event("invitation.revoked"),
        ]
    );
    assert!(!audit_dump(&app.db, &tenant).await.contains(&email));
}

#[tokio::test]
async fn cinquenta_em_aberto() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    for _ in 0..49 {
        app.db
            .invite(&tenant, owner.user, &unique_email("cheia"), "viewer")
            .await;
    }
    // Vencidos, contam para este limite mas não para o do plano.
    app.db.expire_invitations(&tenant).await;
    let emails = [unique_email("bia"), unique_email("caio")];
    let (a, b) = app
        .db
        .race(
            app.db.lock_tenant(&tenant).await,
            invite(&app, &owner, &tenant, &emails[0], "viewer"),
            invite(&app, &owner, &tenant, &emails[1], "viewer"),
        )
        .await;
    let (created, refused) = if a.status == StatusCode::CREATED {
        (a, b)
    } else {
        (b, a)
    };
    let id = id_of(&created);
    assert_eq!(refused.problem(), (409, "invitation-limit"));
    assert_eq!(app.db.open_invitations(&tenant).await.len(), 50);

    // Substituir não abre um a mais.
    let reply = resend(&app, &owner, &tenant, id).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(app.db.open_invitations(&tenant).await.len(), 50);
}

#[tokio::test]
async fn limites_por_hora() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (other, neighbor) = app.founded().await;
    let email = unique_email("bia");
    let first = id_of(&invite(&app, &owner, &tenant, &email, "viewer").await);
    let reply = resend(&app, &owner, &tenant, first).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    id_of(&invite(&app, &owner, &tenant, &email, "viewer").await);
    let blocked = invite(&app, &owner, &tenant, &email.to_uppercase(), "viewer").await;
    assert_eq!(blocked.problem(), (429, "rate-limited"));
    assert_eq!(app.mails(&email).await.len(), 3);
    // Uma empresa não gasta o limite da outra.
    id_of(&invite(&app, &neighbor, &other, &email, "viewer").await);

    for _ in 3..20 {
        id_of(&invite(&app, &owner, &tenant, &unique_email("hora"), "viewer").await);
    }
    let blocked = invite(&app, &owner, &tenant, &unique_email("hora"), "viewer").await;
    assert_eq!(blocked.problem(), (429, "rate-limited"));
}

/// Criar outra empresa não pode zerar a conta de quem convida.
#[tokio::test]
async fn quem_convida_tem_um_limite_somando_as_empresas() {
    let app = TestApp::new().await;
    let (first, owner) = app.founded().await;
    let second = app.db.tenant(owner.user).await;
    let third = app.db.tenant(owner.user).await;
    for tenant in [&first, &second] {
        for _ in 0..20 {
            id_of(&invite(&app, &owner, tenant, &unique_email("soma"), "viewer").await);
            // Para não esbarrar antes no limite do plano.
            app.db.expire_invitations(tenant).await;
        }
    }
    let blocked = invite(&app, &owner, &third, &unique_email("soma"), "viewer").await;
    assert_eq!(blocked.problem(), (429, "rate-limited"));
    assert_eq!(app.db.open_invitations(&third).await.len(), 0);

    let (other, neighbor) = app.founded().await;
    id_of(&invite(&app, &neighbor, &other, &unique_email("soma"), "viewer").await);
}

/// Nem várias pessoas juntas, cada uma com a sua empresa, enchem a caixa de alguém.
#[tokio::test]
async fn um_email_tem_um_limite_somando_as_empresas() {
    let app = TestApp::new().await;
    let email = unique_email("alvo");
    for _ in 0..6 {
        let (tenant, owner) = app.founded().await;
        for _ in 0..3 {
            id_of(&invite(&app, &owner, &tenant, &email, "viewer").await);
        }
    }
    let (tenant, owner) = app.founded().await;
    for _ in 0..2 {
        id_of(&invite(&app, &owner, &tenant, &email, "viewer").await);
    }
    let blocked = invite(&app, &owner, &tenant, &email.to_uppercase(), "viewer").await;
    assert_eq!(blocked.problem(), (429, "rate-limited"));
    assert_eq!(app.mails(&email).await.len(), 20);

    id_of(&invite(&app, &owner, &tenant, &unique_email("outro"), "viewer").await);
}

#[tokio::test]
async fn removido_enquanto_convida() {
    let app = TestApp::new().await;
    let (tenant, _) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    let email = unique_email("bia");
    let mut gate = app.db.lock_tenant(&tenant).await;
    sqlx::query("DELETE FROM tenant_memberships WHERE id = $1")
        .bind(admin.member)
        .execute(&mut *gate)
        .await
        .unwrap();
    let release = async {
        app.db.wait_blocked(&mut gate, 1).await;
        gate.commit().await.unwrap();
    };
    let (reply, ()) = tokio::join!(invite(&app, &admin, &tenant, &email, "viewer"), release);
    assert_eq!(reply.problem(), (404, "not-found"));
    assert!(app.db.open_invitations(&tenant).await.is_empty());
    assert!(app.mails(&email).await.is_empty());
}

#[tokio::test]
async fn corpo_invalido_e_recusado() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let email = unique_email("bia");
    for (body, field) in [
        (json!({ "email": "", "role": "viewer" }), Some("required")),
        (
            json!({ "email": "bia", "role": "viewer" }),
            Some("invalid_email"),
        ),
        (json!({ "email": email, "role": "chefe" }), None),
        (json!({ "email": email }), None),
        (
            json!({ "email": email, "role": "viewer", "tenant_id": tenant.id }),
            None,
        ),
    ] {
        let reply = app
            .post(&path(&tenant), body.clone())
            .session(&owner.session)
            .await;
        assert_eq!(reply.problem(), (422, "validation"), "{body}");
        let errors = reply.field_errors();
        assert_eq!(errors.get("email").map(String::as_str), field, "{body}");
    }
    assert!(app.db.open_invitations(&tenant).await.is_empty());
}
