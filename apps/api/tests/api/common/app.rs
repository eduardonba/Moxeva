//! A API completa sobre o banco de testes, com e-mails em memória.

use std::{
    collections::HashMap, future::IntoFuture, net::SocketAddr, pin::Pin, sync::Arc, time::Duration,
};

use api::{
    AppState, RouterOptions,
    app::Settings,
    build_router,
    modules::auth::{password::Passwords, session},
    shared::{
        background::Background,
        mail::{Mail, Mailer},
        pdf::PdfQueue,
        rate_limit::RateLimiter,
        request::RequestContext,
        secret::Secret,
        token::Token,
    },
};
use axum::{
    Router,
    body::Body,
    extract::connect_info::MockConnectInfo,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use uuid::Uuid;

use super::{TestDb, TestTenant};

pub const ORIGIN: &str = "https://app.teste.example";
pub const PASSWORD: &str = "uma frase bem longa";
pub const COOKIE: &str = "__Host-sid";
pub const ADMIN_COOKIE: &str = "__Host-admin";
pub const AUDIT_IP_KEY: &str = "chave de auditoria dos testes";
pub const SHARE_LINK_KEY: &str = "chave dos links nos testes, com 32";

/// Alguém de uma empresa: a conta, o vínculo e uma sessão aberta.
pub struct Person {
    pub user: Uuid,
    pub email: String,
    pub member: Uuid,
    pub session: String,
}

/// Quem administra o Moxeva, com as duas sessões abertas.
pub struct Admin {
    pub user: Uuid,
    pub email: String,
    pub session: String,
    pub admin: String,
}

pub struct TestApp {
    pub db: TestDb,
    pub state: AppState,
    router: Router,
}

impl TestApp {
    pub async fn new() -> Self {
        Self::with(|_| {}).await
    }

    /// Com alguma peça trocada, como um servidor sem vagas.
    pub async fn with(change: impl FnOnce(&mut AppState)) -> Self {
        let db = TestDb::new().await;
        let mut state = AppState {
            db: db.app.clone(),
            admin: Some(db.admin.clone()),
            passwords: Passwords::new(4, Duration::from_secs(30)).unwrap(),
            limiter: Arc::new(RateLimiter::new(10_000)),
            mailer: Mailer::memory(),
            background: Background::new(64),
            pdf: PdfQueue::new(4, Duration::from_secs(30)),
            settings: Arc::new(Settings {
                app_origin: ORIGIN.into(),
                audit_ip_key: Secret::new(AUDIT_IP_KEY),
                share_link_key: Secret::new(SHARE_LINK_KEY),
            }),
        };
        change(&mut state);
        let router = build_router(
            state.clone(),
            &RouterOptions {
                expose_docs: false,
                request_timeout: Duration::from_secs(60),
            },
        )
        .layer(MockConnectInfo(SocketAddr::from(([127, 0, 0, 1], 50_000))));
        Self { db, state, router }
    }

    pub fn get(&self, path: &str) -> Call {
        self.call(Method::GET, path, None)
    }

    pub fn post(&self, path: &str, body: Value) -> Call {
        self.call(Method::POST, path, Some(body))
    }

    pub fn call(&self, method: Method, path: &str, body: Option<Value>) -> Call {
        Call {
            router: self.router.clone(),
            method,
            path: path.to_owned(),
            body: body.map(|body| ("application/json", body.to_string().into_bytes())),
            cookies: Vec::new(),
            ip: "203.0.113.10".to_owned(),
            origin: ORIGIN.to_owned(),
        }
    }

    /// Conta pronta, sem passar pelo cadastro.
    pub async fn create_user(&self, email: &str, password: &str) -> Uuid {
        let hash = self
            .state
            .passwords
            .hash(Secret::new(password))
            .await
            .unwrap();
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO users (id, email, name, password_hash) VALUES ($1, $2, 'Ana', $3)",
        )
        .bind(id)
        .bind(email)
        .bind(hash)
        .execute(&self.db.owner)
        .await
        .unwrap();
        id
    }

    /// Entra e devolve o token da sessão.
    pub async fn login(&self, email: &str, password: &str) -> String {
        let reply = self
            .post(
                "/v1/auth/login",
                serde_json::json!({ "email": email, "password": password }),
            )
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        reply.session()
    }

    /// Sessão aberta para a pessoa, sem o custo de conferir uma senha.
    pub async fn session_for(&self, user: Uuid) -> String {
        let context = RequestContext {
            ip: [203, 0, 113, 10].into(),
            user_agent: None,
            request_id: None,
        };
        let mut conn = self.db.app.acquire().await.unwrap();
        let token = session::create(&mut conn, user, &context).await.unwrap();
        token.expose().to_owned()
    }

    /// Pessoa nova que administra o Moxeva, já com a senha conferida.
    pub async fn platform_admin(&self) -> Admin {
        let (user, email) = self.db.person("Dona do Moxeva").await;
        self.db.grant_admin(user).await;
        let session = self.session_for(user).await;
        let token = Token::generate().unwrap();
        sqlx::query(
            "INSERT INTO platform_sessions (token_hash, user_id, session_id)
             VALUES ($1, $2, (SELECT id FROM user_sessions WHERE user_id = $2))",
        )
        .bind(token.hash().as_slice())
        .bind(user)
        .execute(&self.db.owner)
        .await
        .unwrap();
        Admin {
            user,
            email,
            session,
            admin: token.expose().to_owned(),
        }
    }

    /// Pedido de quem administra, com os dois cookies.
    pub fn as_admin(&self, method: Method, path: &str, body: Option<Value>, who: &Admin) -> Call {
        self.call(method, path, body)
            .session(&who.session)
            .admin(&who.admin)
    }

    /// Pessoa nova com esta função numa empresa nova: a sessão dela e a empresa.
    pub async fn member(&self, role: &str) -> (String, TestTenant) {
        let person = self.db.user().await;
        let tenant = if role == "owner" {
            self.db.tenant(person).await
        } else {
            let tenant = self.db.tenant(self.db.user().await).await;
            self.db.join(&tenant, person, role).await;
            tenant
        };
        (self.session_for(person).await, tenant)
    }

    /// Pessoa nova nesta empresa, com esta função. O nome dela é a função.
    pub async fn joins(&self, tenant: &TestTenant, role: &str) -> Person {
        let (user, email) = self.db.person(role).await;
        self.db.join(tenant, user, role).await;
        self.person_in(tenant, user, email).await
    }

    /// Empresa nova e quem a criou.
    pub async fn founded(&self) -> (TestTenant, Person) {
        let (user, email) = self.db.person("owner").await;
        let tenant = self.db.tenant(user).await;
        let person = self.person_in(&tenant, user, email).await;
        (tenant, person)
    }

    async fn person_in(&self, tenant: &TestTenant, user: Uuid, email: String) -> Person {
        let (member, _) = self.db.membership(tenant, user).await.unwrap();
        Person {
            user,
            email,
            member,
            session: self.session_for(user).await,
        }
    }

    /// E-mails enviados para o endereço, depois de esperar as tarefas de fundo.
    pub async fn mails(&self, email: &str) -> Vec<Mail> {
        self.state.background.idle().await;
        let mut mails = self.state.mailer.sent();
        mails.retain(|mail| mail.to == email);
        mails
    }

    /// Token do último link enviado para o endereço.
    pub async fn last_link(&self, email: &str) -> String {
        let mails = self.mails(email).await;
        let text = &mails.last().expect("nenhum e-mail enviado").text;
        let (_, rest) = text.split_once("?token=").expect("e-mail sem link");
        rest.chars().take_while(char::is_ascii_hexdigit).collect()
    }

    /// Ações auditadas em que a pessoa aparece como autora ou como alvo.
    pub async fn audit_actions(&self, user: Uuid) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT action FROM audit_logs WHERE actor_user_id = $1 OR entity_id = $1 ORDER BY id",
        )
        .bind(user)
        .fetch_all(&self.db.owner)
        .await
        .unwrap()
    }
}

/// Requisição em montagem. Sai com `.await`.
pub struct Call {
    router: Router,
    method: Method,
    path: String,
    /// Tipo e conteúdo.
    body: Option<(&'static str, Vec<u8>)>,
    cookies: Vec<String>,
    ip: String,
    origin: String,
}

impl Call {
    /// Token da sessão que vai no cookie.
    pub fn session(mut self, token: &str) -> Self {
        self.cookies.push(format!("{COOKIE}={token}"));
        self
    }

    /// Token da sessão administrativa, no cookie dela.
    pub fn admin(mut self, token: &str) -> Self {
        self.cookies.push(format!("{ADMIN_COOKIE}={token}"));
        self
    }

    /// Um arquivo no lugar do JSON.
    pub fn file(mut self, content_type: &'static str, bytes: Vec<u8>) -> Self {
        self.body = Some((content_type, bytes));
        self
    }

    /// Como se o pedido saísse da página de outro site.
    pub fn with_origin(mut self, origin: &str) -> Self {
        origin.clone_into(&mut self.origin);
        self
    }

    pub fn with_ip(mut self, ip: &str) -> Self {
        ip.clone_into(&mut self.ip);
        self
    }
}

impl IntoFuture for Call {
    type Output = Reply;
    type IntoFuture = Pin<Box<dyn Future<Output = Reply> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let mut request = Request::builder()
                .method(self.method)
                .uri(&self.path)
                .header(header::ORIGIN, &self.origin)
                .header(header::USER_AGENT, "Navegador de teste")
                .header("x-forwarded-for", &self.ip);
            if !self.cookies.is_empty() {
                request = request.header(header::COOKIE, self.cookies.join("; "));
            }
            let request = match self.body {
                Some((content_type, bytes)) => request
                    .header(header::CONTENT_TYPE, content_type)
                    .body(Body::from(bytes)),
                None => request.body(Body::empty()),
            };
            let response = self.router.oneshot(request.unwrap()).await.unwrap();
            let (parts, body) = response.into_parts();
            let bytes = body.collect().await.unwrap().to_bytes();
            Reply {
                status: parts.status,
                headers: parts.headers,
                body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
                text: String::from_utf8_lossy(&bytes).into_owned(),
                bytes: bytes.to_vec(),
            }
        })
    }
}

#[derive(Debug)]
pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
    pub text: String,
    pub bytes: Vec<u8>,
}

impl Reply {
    pub fn set_cookie(&self) -> Option<&str> {
        self.headers.get(header::SET_COOKIE)?.to_str().ok()
    }

    /// Token da sessão recém-aberta.
    pub fn session(&self) -> String {
        let cookie = self.set_cookie().expect("resposta sem cookie");
        let value = cookie
            .strip_prefix("__Host-sid=")
            .expect("cookie inesperado");
        value.split(';').next().unwrap_or_default().to_owned()
    }

    /// Status e `type` do erro.
    pub fn problem(&self) -> (u16, &str) {
        (
            self.status.as_u16(),
            self.body["type"].as_str().unwrap_or_default(),
        )
    }

    /// Campos recusados, como `campo: código`.
    pub fn field_errors(&self) -> HashMap<String, String> {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        self.body["errors"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|error| (text(&error["field"]), text(&error["code"])))
            .collect()
    }

    /// O que um atacante consegue comparar entre duas respostas.
    pub fn fingerprint(&self) -> (StatusCode, String, Vec<String>) {
        let mut names: Vec<String> = self.headers.keys().map(ToString::to_string).collect();
        names.sort();
        (self.status, self.text.clone(), names)
    }
}
