//! Mudar função, remover e sair: ninguém ganha mais do que lhe deram, e sempre sobra um Dono.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{
    TestTenant,
    app::{Person, Reply, TestApp},
    unaudited_pool, unique_email,
};

fn path(tenant: &TestTenant, member: Uuid) -> String {
    format!("/v1/t/{}/members/{member}", tenant.slug)
}

async fn change(
    app: &TestApp,
    by: &Person,
    tenant: &TestTenant,
    member: Uuid,
    role: &str,
) -> Reply {
    let body = Some(json!({ "role": role }));
    app.call(Method::PATCH, &path(tenant, member), body)
        .session(&by.session)
        .await
}

async fn remove(app: &TestApp, by: &Person, tenant: &TestTenant, member: Uuid) -> Reply {
    app.call(Method::DELETE, &path(tenant, member), None)
        .session(&by.session)
        .await
}

async fn leave(app: &TestApp, person: &Person, tenant: &TestTenant) -> Reply {
    let path = format!("/v1/t/{}/leave", tenant.slug);
    app.call(Method::POST, &path, None)
        .session(&person.session)
        .await
}

/// Função atual da pessoa na empresa. Vazio se ela não participa.
async fn role_of(app: &TestApp, tenant: &TestTenant, person: &Person) -> Option<String> {
    let found = app.db.membership(tenant, person.user).await;
    found.map(|(_, role)| role)
}

#[tokio::test]
async fn ninguem_muda_a_propria_funcao() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    // Com outro Dono, a recusa não vem da regra do último.
    app.joins(&tenant, "owner").await;
    let admin = app.joins(&tenant, "admin").await;
    for (person, role) in [(&owner, "owner"), (&admin, "admin")] {
        for reply in [
            change(&app, person, &tenant, person.member, "viewer").await,
            change(&app, person, &tenant, person.member, role).await,
            remove(&app, person, &tenant, person.member).await,
        ] {
            assert_eq!(reply.problem(), (403, "forbidden"), "{role}");
        }
        assert_eq!(role_of(&app, &tenant, person).await.as_deref(), Some(role));
    }
}

#[tokio::test]
async fn so_concede_o_que_tem() {
    let app = TestApp::new().await;
    let (tenant, _) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    let target = app.joins(&tenant, "sales").await;

    let reply = change(&app, &admin, &tenant, target.member, "owner").await;
    assert_eq!(reply.problem(), (403, "forbidden"));
    let role = role_of(&app, &tenant, &target).await;
    assert_eq!(role.as_deref(), Some("sales"));
    // A tentativa fica registrada na empresa.
    let denied = json!({ "permission": "owners.manage" });
    assert_eq!(
        app.db.events(tenant.id).await,
        [("access.denied".to_owned(), Some(admin.user), denied)]
    );

    let reply = change(&app, &admin, &tenant, target.member, "admin").await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    assert_eq!(reply.body["id"], json!(target.member));
    assert_eq!(reply.body["role"], "admin");
    assert_eq!(reply.body["manageable"], true);
    let role = role_of(&app, &tenant, &target).await;
    assert_eq!(role.as_deref(), Some("admin"));
}

#[tokio::test]
async fn administrador_nao_toca_no_dono() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    for reply in [
        change(&app, &admin, &tenant, owner.member, "viewer").await,
        remove(&app, &admin, &tenant, owner.member).await,
    ] {
        assert_eq!(reply.problem(), (403, "forbidden"));
    }
    let role = role_of(&app, &tenant, &owner).await;
    assert_eq!(role.as_deref(), Some("owner"));
}

#[tokio::test]
async fn dono_muda_e_remove_outro_dono() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (first, second) = (
        app.joins(&tenant, "owner").await,
        app.joins(&tenant, "owner").await,
    );
    let reply = change(&app, &owner, &tenant, first.member, "viewer").await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let role = role_of(&app, &tenant, &first).await;
    assert_eq!(role.as_deref(), Some("viewer"));
    let reply = remove(&app, &owner, &tenant, second.member).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(role_of(&app, &tenant, &second).await, None);
}

#[tokio::test]
async fn ultimo_dono_nao_sai() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    app.joins(&tenant, "admin").await;
    let reply = leave(&app, &owner, &tenant).await;
    assert_eq!(reply.problem(), (409, "last-owner"));
    let role = role_of(&app, &tenant, &owner).await;
    assert_eq!(role.as_deref(), Some("owner"));

    app.joins(&tenant, "owner").await;
    let reply = leave(&app, &owner, &tenant).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(role_of(&app, &tenant, &owner).await, None);
}

#[tokio::test]
async fn dois_donos_saindo_juntos() {
    let app = TestApp::new().await;
    let (tenant, first) = app.founded().await;
    let second = app.joins(&tenant, "owner").await;
    let (a, b) = app
        .db
        .race(
            app.db.lock_tenant(&tenant).await,
            leave(&app, &first, &tenant),
            leave(&app, &second, &tenant),
        )
        .await;
    let mut statuses = [a.status.as_u16(), b.status.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [204, 409]);
    assert_eq!(app.db.count_role(&tenant, "owner").await, 1);
}

#[tokio::test]
async fn dois_donos_removendo_um_ao_outro() {
    let app = TestApp::new().await;
    let (tenant, first) = app.founded().await;
    let second = app.joins(&tenant, "owner").await;
    let (a, b) = app
        .db
        .race(
            app.db.lock_tenant(&tenant).await,
            remove(&app, &first, &tenant, second.member),
            remove(&app, &second, &tenant, first.member),
        )
        .await;
    let mut statuses = [a.status.as_u16(), b.status.as_u16()];
    statuses.sort_unstable();
    // Quem perdeu a corrida já não participa: para ele, a empresa não existe.
    assert_eq!(statuses, [204, 404]);
    assert_eq!(app.db.count_role(&tenant, "owner").await, 1);
}

#[tokio::test]
async fn perde_o_poder_enquanto_espera() {
    let app = TestApp::new().await;
    let (tenant, _) = app.founded().await;
    for (sql, expected) in [
        (
            "DELETE FROM tenant_memberships WHERE id = $1",
            (404, "not-found"),
        ),
        (
            "UPDATE tenant_memberships SET role_key = 'viewer' WHERE id = $1",
            (403, "forbidden"),
        ),
    ] {
        let admin = app.joins(&tenant, "admin").await;
        let target = app.joins(&tenant, "sales").await;
        let mut gate = app.db.lock_tenant(&tenant).await;
        sqlx::query(sql)
            .bind(admin.member)
            .execute(&mut *gate)
            .await
            .unwrap();
        let release = async {
            app.db.wait_blocked(&mut gate, 1).await;
            gate.commit().await.unwrap();
        };
        let (reply, ()) = tokio::join!(
            change(&app, &admin, &tenant, target.member, "admin"),
            release
        );
        assert_eq!(reply.problem(), expected, "{sql}");
        let role = role_of(&app, &tenant, &target).await;
        assert_eq!(role.as_deref(), Some("sales"), "{sql}");
    }
}

#[tokio::test]
async fn mudanca_vale_no_proximo_pedido() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let admin = app.joins(&tenant, "admin").await;
    let open = format!("/v1/t/{}", tenant.slug);

    change(&app, &owner, &tenant, admin.member, "viewer").await;
    let reply = app.get(&open).session(&admin.session).await;
    assert_eq!(reply.body["role"], "viewer");
    assert_eq!(reply.body["permissions"], json!([]));

    remove(&app, &owner, &tenant, admin.member).await;
    let reply = app.get(&open).session(&admin.session).await;
    assert_eq!(reply.problem(), (404, "not-found"));
    let me = app.get("/v1/me").session(&admin.session).await;
    assert_eq!(me.body["tenants"], json!([]));
    assert_eq!(me.body["last_tenant"], Value::Null);
}

/// Sem isto, um Administrador prestes a ser removido deixaria uma porta aberta.
#[tokio::test]
async fn convites_de_quem_perde_poder_sao_cancelados() {
    let app = TestApp::new().await;
    for (action, survives) in [
        ("sales", false),
        ("remove", false),
        ("leave", false),
        ("owner", true),
    ] {
        let (tenant, owner) = app.founded().await;
        let admin = app.joins(&tenant, "admin").await;
        let email = unique_email("convidada");
        let (from_owner, _) = app
            .db
            .invite(&tenant, owner.user, &unique_email("outra"), "viewer")
            .await;
        let (from_admin, _) = app.db.invite(&tenant, admin.user, &email, "viewer").await;

        let reply = match action {
            "remove" => remove(&app, &owner, &tenant, admin.member).await,
            "leave" => leave(&app, &admin, &tenant).await,
            role => change(&app, &owner, &tenant, admin.member, role).await,
        };
        assert!(reply.status.is_success(), "{action}: {:?}", reply.body);
        let expected = if survives {
            vec![from_owner, from_admin]
        } else {
            vec![from_owner]
        };
        assert_eq!(app.db.open_invitations(&tenant).await, expected, "{action}");
    }
}

#[tokio::test]
async fn cada_mudanca_e_auditada_uma_vez() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (bia, caio) = (
        app.joins(&tenant, "admin").await,
        app.joins(&tenant, "viewer").await,
    );
    app.db
        .invite(&tenant, bia.user, &unique_email("convidada"), "viewer")
        .await;
    // O segundo pedido não muda nada: responde igual e não registra nada.
    for _ in 0..2 {
        let reply = change(&app, &owner, &tenant, bia.member, "sales").await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        assert_eq!(reply.body["role"], "sales");
    }
    remove(&app, &owner, &tenant, bia.member).await;
    leave(&app, &caio, &tenant).await;

    let event = |action: &str, by: &Person, changes| (action.to_owned(), Some(by.user), changes);
    assert_eq!(
        app.db.events(tenant.id).await,
        [
            event(
                "member.role_changed",
                &owner,
                json!({ "role": { "from": "admin", "to": "sales" }, "invitations_revoked": 1 }),
            ),
            event(
                "member.removed",
                &owner,
                json!({ "role": "sales", "invitations_revoked": 0 }),
            ),
            event(
                "member.left",
                &caio,
                json!({ "role": "viewer", "invitations_revoked": 0 }),
            ),
        ]
    );
    // A pessoa afetada fica identificada no registro.
    assert_eq!(
        app.audit_actions(bia.user).await,
        ["member.role_changed", "member.removed"]
    );
}

/// Se o registro falha, a mudança é desfeita, e nenhum e-mail sai.
#[tokio::test]
async fn sem_auditoria_nada_muda() {
    let app = TestApp::with(|state| state.db = unaudited_pool()).await;
    app.db.break_audit().await;
    let (tenant, owner) = app.founded().await;
    let target = app.joins(&tenant, "admin").await;
    let kept = unique_email("aberto");
    let (open, _) = app.db.invite(&tenant, owner.user, &kept, "viewer").await;
    let email = unique_email("novo");
    let invitations = format!("/v1/t/{}/invitations", tenant.slug);
    let cancel = format!("{invitations}/{open}");
    let body = json!({ "email": email, "role": "viewer" });

    for reply in [
        change(&app, &owner, &tenant, target.member, "viewer").await,
        remove(&app, &owner, &tenant, target.member).await,
        leave(&app, &target, &tenant).await,
        app.post(&invitations, body).session(&owner.session).await,
        app.call(Method::DELETE, &cancel, None)
            .session(&owner.session)
            .await,
    ] {
        let status = StatusCode::INTERNAL_SERVER_ERROR;
        assert_eq!(reply.status, status, "{:?}", reply.body);
    }
    let role = role_of(&app, &tenant, &target).await;
    assert_eq!(role.as_deref(), Some("admin"));
    assert_eq!(app.db.open_invitations(&tenant).await, [open]);
    assert!(app.mails(&email).await.is_empty());
}

#[tokio::test]
async fn membro_de_outra_empresa_nao_existe() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let (other, _) = app.founded().await;
    let foreign = app.joins(&other, "viewer").await;
    // A rota existe: o mesmo pedido funciona com alguém da própria empresa.
    let member = app.joins(&tenant, "viewer").await.member;
    let reply = app
        .call(
            Method::PATCH,
            &path(&tenant, member),
            Some(json!({ "role": "admin" })),
        )
        .session(&owner.session)
        .await;
    assert_eq!(reply.status, 200, "{}", reply.body);

    for member in [foreign.member.to_string(), "abc".into(), "%00".into()] {
        let path = format!("/v1/t/{}/members/{member}", tenant.slug);
        for (method, body) in [
            (Method::PATCH, Some(json!({ "role": "admin" }))),
            (Method::DELETE, None),
        ] {
            let reply = app.call(method, &path, body).session(&owner.session).await;
            assert_eq!(reply.problem(), (404, "not-found"), "{path}");
        }
    }
    let role = role_of(&app, &other, &foreign).await;
    assert_eq!(role.as_deref(), Some("viewer"));
}

#[tokio::test]
async fn corpo_invalido_e_recusado() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let target = app.joins(&tenant, "viewer").await;
    for body in [
        json!({ "role": "chefe" }),
        json!({ "role": "Admin" }),
        json!({}),
        json!({ "role": "admin", "user_id": owner.user }),
    ] {
        let reply = app
            .call(
                Method::PATCH,
                &path(&tenant, target.member),
                Some(body.clone()),
            )
            .session(&owner.session)
            .await;
        assert_eq!(reply.problem(), (422, "validation"), "{body}");
    }
    let role = role_of(&app, &tenant, &target).await;
    assert_eq!(role.as_deref(), Some("viewer"));
}

/// O limite vale para quem cria, e não para quem recebe a função numa empresa que já existe.
#[tokio::test]
async fn promover_quem_ja_e_dono_de_cinco() {
    let app = TestApp::new().await;
    let (tenant, owner) = app.founded().await;
    let target = app.joins(&tenant, "admin").await;
    for _ in 0..5 {
        app.db.tenant(target.user).await;
    }
    let reply = change(&app, &owner, &tenant, target.member, "owner").await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let reply = app
        .post("/v1/tenants", json!({ "name": "Mais uma" }))
        .session(&target.session)
        .await;
    assert_eq!(reply.problem(), (409, "tenant-limit"));
}
