//! Inventário de acesso: nenhuma rota nova nasce sem declarar quem pode chamá-la, e a declaração
//! é conferida contra o comportamento real.
use crate::common::{MATRIX, app::TestApp};
use axum::http::Method;
use serde_json::Value;

/// Método, caminho e o que a rota declara em `x-access`.
pub fn declared_routes() -> Vec<(Method, String, Option<String>)> {
    let spec: Value = serde_json::to_value(api::openapi::spec()).unwrap();
    let mut routes = Vec::new();
    for (path, operations) in spec["paths"].as_object().unwrap() {
        for (method, operation) in operations.as_object().unwrap() {
            routes.push((
                method.to_uppercase().parse().unwrap(),
                path.clone(),
                operation["x-access"].as_str().map(ToOwned::to_owned),
            ));
        }
    }
    routes
}

/// Rotas dentro de uma empresa: as que pedem vínculo (`member`) ou uma permissão.
pub fn tenant_routes() -> Vec<(Method, String, String)> {
    let routes: Vec<_> = declared_routes()
        .into_iter()
        .filter_map(|(method, path, access)| Some((method, path, access?)))
        .filter(|(_, _, access)| !matches!(access.as_str(), "public" | "session" | "platform"))
        .collect();
    assert!(routes.len() >= 59, "{}", routes.len());
    routes
}

pub fn concrete(path: &str, slug: &str) -> String {
    let unknown = "0190a5b0-0000-7000-8000-000000000000";
    path.replace("{id}", unknown)
        .replace("{contact_id}", unknown)
        .replace("{slug}", slug)
}

/// Toda referência do contrato existe. Um tipo que só aparece numa consulta não entra sozinho.
#[test]
fn contrato_sem_referencia_solta() {
    fn walk<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
        match value {
            Value::Object(fields) => {
                found.extend(fields.get("$ref").and_then(Value::as_str));
                fields.values().for_each(|value| walk(value, found));
            }
            Value::Array(items) => items.iter().for_each(|value| walk(value, found)),
            _ => {}
        }
    }
    let spec = serde_json::to_value(api::openapi::spec()).unwrap();
    let mut found = Vec::new();
    walk(&spec, &mut found);
    assert!(found.len() > 100);
    for reference in found {
        let pointer = reference.trim_start_matches('#');
        assert!(spec.pointer(pointer).is_some(), "{reference}");
    }
}

/// O nome da rota vira o do tipo no site: com dois iguais, um deles leria a resposta do outro.
#[test]
fn nome_de_rota_sem_repeticao() {
    let spec = serde_json::to_value(api::openapi::spec()).unwrap();
    let mut seen = std::collections::HashSet::new();
    for (path, methods) in spec["paths"].as_object().unwrap() {
        for operation in methods.as_object().unwrap().values() {
            let name = operation["operationId"].as_str().unwrap();
            assert!(seen.insert(name), "{path}: {name}");
        }
    }
}

#[test]
fn toda_rota_v1_declara_o_acesso() {
    let v1: Vec<_> = declared_routes()
        .into_iter()
        .filter(|(_, path, _)| path.starts_with("/v1/"))
        .collect();
    assert!(v1.len() >= 83, "{}", v1.len());
    for (method, path, access) in v1 {
        let access = access.unwrap_or_default();
        let inside_tenant = access == "member" || MATRIX[0].1.contains(&access.as_str());
        assert!(
            inside_tenant || matches!(access.as_str(), "public" | "session" | "platform"),
            "{method} {path}: declare x-access"
        );
        // As da administração do Moxeva, e só elas: o site bloqueia o acesso pelo caminho.
        assert_eq!(
            path == "/v1/admin" || path.starts_with("/v1/admin/"),
            access == "platform",
            "{method} {path}: {access}"
        );
        // Os dois andam juntos: rota de empresa sem vínculo conferido seria uma porta aberta.
        assert_eq!(
            path.starts_with("/v1/t/{slug}"),
            inside_tenant,
            "{method} {path}: {access}"
        );
    }
}

#[tokio::test]
async fn rota_com_sessao_recusa_quem_nao_entrou() {
    let app = TestApp::new().await;
    let mut checked = 0;
    for (method, path, access) in declared_routes() {
        // As da administração respondem 404: `platform_access`.
        if access.is_none_or(|access| matches!(access.as_str(), "public" | "platform")) {
            continue;
        }
        let reply = app
            .call(method.clone(), &concrete(&path, "empresa"), None)
            .await;
        assert_eq!(reply.problem(), (401, "unauthenticated"), "{method} {path}");
        checked += 1;
    }
    assert!(checked >= 8, "{checked}");
}

#[tokio::test]
async fn rota_de_empresa_recusa_quem_nao_participa() {
    let app = TestApp::new().await;
    let (session, _) = app.member("owner").await;
    let (_, other) = app.member("owner").await;
    for (method, path, _) in tenant_routes() {
        let reply = app
            .call(method.clone(), &concrete(&path, &other.slug), None)
            .session(&session)
            .await;
        assert_eq!(reply.problem(), (404, "not-found"), "{method} {path}");
    }
}

/// Toda rota de empresa com cada função: a recusa acontece exatamente quando falta a permissão.
#[tokio::test]
async fn rota_de_empresa_segue_a_matriz() {
    let app = TestApp::new().await;
    for (role, granted) in MATRIX {
        for (method, path, access) in tenant_routes() {
            // Uma pessoa por rota: uma delas é a de sair da empresa.
            let (session, tenant) = app.member(role).await;
            let reply = app
                .call(method.clone(), &concrete(&path, &tenant.slug), None)
                .session(&session)
                .await;
            if access == "member" || granted.contains(&access.as_str()) {
                assert!(
                    !matches!(reply.status.as_u16(), 401 | 403),
                    "{role} {method} {path}: {}",
                    reply.status
                );
            } else {
                assert_eq!(
                    reply.problem(),
                    (403, "forbidden"),
                    "{role} {method} {path}"
                );
            }
        }
    }
}
