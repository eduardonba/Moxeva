//! Conta de demonstração, para experimentar o produto em desenvolvimento. Os dados entram pelas
//! rotas da API, como se alguém os digitasse: valem as mesmas regras e a mesma auditoria.
//! Todo nome e todo título termina em "(demonstração)", para nenhum parecer de verdade.

use std::{
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::{Method, Request, header},
};
use serde_json::{Value, json};
use time::OffsetDateTime;
use tower::ServiceExt;

use crate::{
    app::{AppState, RouterOptions, build_router},
    modules::{
        auth::{self, session},
        tenants::{self, UserTx},
    },
    shared::{
        audit::{self, AccountAction, AuditEvent},
        mail::Mailer,
        request::RequestContext,
        secret::Secret,
        token::Token,
    },
};

const PASSWORD_CHARS: usize = 24;
const USER_AGENT: &str = "api seed-demo";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_REPLY_BYTES: usize = 1024 * 1024;
const VALID_DAYS: i64 = 30;

/// Tipo e nome.
const CUSTOMERS: [(&str, &str); 4] = [
    ("company", "Ótica Central"),
    ("company", "Padaria do Largo"),
    ("person", "Maria Souza"),
    ("person", "João Lima"),
];

/// Tipo, nome, unidade e preço.
const CATALOG: [(&str, &str, &str, &str); 6] = [
    ("service", "Visita técnica", "un", "150.00"),
    ("service", "Instalação", "hora", "90.00"),
    ("service", "Pintura", "m²", "38.50"),
    ("product", "Tinta acrílica", "l", "34.90"),
    ("product", "Luminária", "un", "129.90"),
    ("product", "Prateleira", "un", "210.00"),
];

/// Até onde vai a proposta de um orçamento.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    None,
    Draft,
    Sent,
    Viewed,
    Answered(&'static str),
}

/// Título, cliente, itens do catálogo com a quantidade, e até onde vai.
type DemoBudget = (&'static str, usize, &'static [(usize, &'static str)], Stage);

const BUDGETS: [DemoBudget; 6] = [
    (
        "Reforma da vitrine",
        0,
        &[(0, "1"), (2, "24"), (3, "10")],
        Stage::Answered("approved"),
    ),
    (
        "Prateleiras do depósito",
        1,
        &[(5, "6"), (1, "3.5")],
        Stage::Answered("rejected"),
    ),
    (
        "Iluminação da sala",
        2,
        &[(4, "4"), (1, "2")],
        Stage::Viewed,
    ),
    (
        "Pintura do quarto",
        3,
        &[(2, "18.75"), (3, "8")],
        Stage::Sent,
    ),
    ("Fachada da loja", 0, &[(2, "60"), (3, "25")], Stage::Draft),
    ("Visita ao salão", 1, &[(0, "1")], Stage::None),
];

fn marked(name: &str) -> String {
    format!("{name} (demonstração)")
}

type DemoResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Cria a conta, a empresa e os dados. Devolve a senha, que é aleatória e não fica guardada em lugar
/// nenhum. Nenhum e-mail sai.
pub async fn seed(state: &AppState, email: &str) -> DemoResult<Secret> {
    let random = Token::generate()?;
    let password = Secret::new(&random.expose()[..PASSWORD_CHARS]);
    let hash = state.passwords.hash(password.clone()).await?;
    let request = RequestContext {
        ip: Ipv4Addr::LOCALHOST.into(),
        user_agent: Some(USER_AGENT.to_owned()),
        request_id: None,
    };
    let mut tx = state.db.begin().await?;
    let created = auth::insert_account(&mut *tx, "Pessoa de demonstração", email, &hash).await?;
    let Some(user_id) = created else {
        return Err(format!(
            "a conta {email} já existe. Para trocar a senha, use \"Esqueci minha senha\" no site"
        )
        .into());
    };
    let event = AuditEvent {
        action: AccountAction::Signup.into(),
        actor: Some(user_id),
        entity: Some(("user", user_id)),
        changes: None,
    };
    audit::record(&mut tx, &state.settings, &request, event).await?;
    tx.commit().await?;

    let tx = UserTx::begin(&state.db, user_id).await?;
    let (tx, slug) =
        tenants::found(tx, &state.settings, &request, "Empresa de demonstração").await?;
    tx.commit().await?;

    let mut conn = state.db.acquire().await?;
    let token = session::create(&mut conn, user_id, &request).await?;
    drop(conn);
    let filled = Desk::new(state, &slug, &token).fill().await;
    let mut conn = state.db.acquire().await?;
    session::revoke_token(&mut conn, &token).await?;
    filled.map_err(|error| {
        format!(
            "a conta {email} foi criada, mas faltam dados: {error}. Para entrar nela, use \"Esqueci \
             minha senha\" no site"
        )
    })?;
    Ok(password)
}

/// Quem usa a API com a sessão da pessoa de demonstração.
struct Desk {
    state: AppState,
    router: Router,
    /// Endereço da empresa na API.
    tenant: String,
    cookie: String,
}

impl Desk {
    fn new(state: &AppState, slug: &str, token: &Token) -> Self {
        let state = AppState {
            // A resposta de um cliente avisa a empresa por e-mail. Aqui o aviso não sai da memória.
            mailer: Mailer::memory(),
            ..state.clone()
        };
        let options = RouterOptions {
            expose_docs: false,
            request_timeout: REQUEST_TIMEOUT,
        };
        Self {
            router: build_router(state.clone(), &options),
            state,
            tenant: format!("/v1/t/{slug}"),
            cookie: format!("{}={}", session::COOKIE, token.expose()),
        }
    }

    async fn fill(&self) -> DemoResult<()> {
        let mut customers = Vec::new();
        for (position, (kind, name)) in CUSTOMERS.into_iter().enumerate() {
            let body = json!({
                "kind": kind,
                "name": marked(name),
                "document": null,
                "email": format!("cliente{}@moxeva.example", position + 1),
                "phone": null,
                "notes": null,
                "address": null,
            });
            customers.push(self.post("/customers", body).await?);
        }
        let mut catalog = Vec::new();
        for (kind, name, unit, price) in CATALOG {
            let body = json!({
                "kind": kind,
                "name": marked(name),
                "code": null,
                "description": null,
                "unit": unit,
                "unit_price": price,
            });
            catalog.push(self.post("/catalog", body).await?);
        }
        for budget in BUDGETS {
            self.budget(&customers, &catalog, budget).await?;
        }
        // O aviso da resposta roda em segundo plano e usa o banco.
        self.state.background.idle().await;
        Ok(())
    }

    async fn budget(
        &self,
        customers: &[Value],
        catalog: &[Value],
        (title, customer, items, stage): DemoBudget,
    ) -> DemoResult<()> {
        let title = marked(title);
        let customer = &customers[customer]["id"];
        let valid_until = (OffsetDateTime::now_utc() + time::Duration::days(VALID_DAYS)).date();
        let valid_until = valid_until.to_string();
        let items: Vec<_> = items
            .iter()
            .map(|&(item, quantity)| {
                let item = &catalog[item];
                json!({
                    "catalog_item_id": item["id"],
                    "name": item["name"],
                    "description": null,
                    "unit": item["unit"],
                    "quantity": quantity,
                    "unit_price": item["unit_price"],
                    "discount": null,
                })
            })
            .collect();
        let created = self
            .post(
                "/budgets",
                json!({ "customer_id": customer, "title": title }),
            )
            .await?;
        let budget = path("/budgets", &created);
        let content = json!({
            "customer_id": customer,
            "title": title,
            "notes": null,
            "valid_until": valid_until,
            "discount": null,
            "items": items,
        });
        let body = json!({ "revision": created["revision"], "budget": content });
        self.put(&budget, body).await?;
        if stage == Stage::None {
            return Ok(());
        }

        let draft = self
            .post(&format!("{budget}/proposals"), Value::Null)
            .await?;
        let proposal = path("/proposals", &draft);
        let content = json!({
            "title": title,
            "intro": null,
            "terms": "Metade na aprovação e metade na entrega.",
            "valid_until": valid_until,
        });
        let body = json!({ "revision": draft["revision"], "proposal": content });
        let draft = self.put(&proposal, body).await?;
        if stage == Stage::Draft {
            return Ok(());
        }

        let body = json!({
            "revision": draft["revision"],
            "budget_revision": draft["budget_revision"],
        });
        let link = self.post(&format!("{proposal}/send"), body).await?;
        let token = link["url"].as_str().and_then(|url| url.rsplit('/').next());
        if stage >= Stage::Viewed {
            self.public("viewed", json!({ "token": token })).await?;
        }
        if let Stage::Answered(decision) = stage {
            let body = json!({
                "token": token,
                "decision": decision,
                "name": marked("Cliente"),
                "note": null,
            });
            self.public("answer", body).await?;
        }
        Ok(())
    }

    async fn post(&self, rest: &str, body: Value) -> DemoResult<Value> {
        let path = format!("{}{rest}", self.tenant);
        self.call(Method::POST, &path, Some(&self.cookie), body)
            .await
    }

    async fn put(&self, rest: &str, body: Value) -> DemoResult<Value> {
        let path = format!("{}{rest}", self.tenant);
        self.call(Method::PUT, &path, Some(&self.cookie), body)
            .await
    }

    /// O cliente, que não tem sessão.
    async fn public(&self, action: &str, body: Value) -> DemoResult<Value> {
        let path = format!("/v1/public/proposals/{action}");
        self.call(Method::POST, &path, None, body).await
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        cookie: Option<&str>,
        body: Value,
    ) -> DemoResult<Value> {
        let peer = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .extension(ConnectInfo(peer))
            .header(header::ORIGIN, &*self.state.settings.app_origin)
            .header(header::USER_AGENT, USER_AGENT)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let request = request.body(Body::from(body.to_string()))?;
        let response = self.router.clone().oneshot(request).await?;
        let status = response.status();
        let bytes = to_bytes(response.into_body(), MAX_REPLY_BYTES).await?;
        if !status.is_success() {
            // O endereço não leva o link do cliente, que vai no corpo.
            return Err(format!("{path} respondeu {status}").into());
        }
        if bytes.is_empty() {
            return Ok(Value::Null);
        }
        Ok(serde_json::from_slice(&bytes)?)
    }
}

/// `/budgets/<id>` do que acabou de ser criado.
fn path(kind: &str, record: &Value) -> String {
    format!("{kind}/{}", record["id"].as_str().unwrap_or_default())
}
