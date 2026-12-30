//! Criar, ver e listar orçamentos.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    common::{
        TestTenant,
        app::{Person, Reply, TestApp},
    },
    customers::{CPF, customer, with},
};

/// Uma empresa com um cliente e quem a criou.
pub struct Desk {
    pub app: TestApp,
    pub tenant: TestTenant,
    pub ana: Person,
    pub customer: Value,
}

pub fn id(record: &Value) -> &str {
    record["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{record:?}"))
}

impl Desk {
    pub async fn new() -> Self {
        let app = TestApp::new().await;
        let (tenant, ana) = app.founded().await;
        let mut desk = Self {
            app,
            tenant,
            ana,
            customer: Value::Null,
        };
        desk.customer = desk.add("/customers", customer("Cliente")).await;
        desk
    }

    /// Pedido de quem criou a empresa. `rest` vem depois do endereço dela.
    pub async fn call(&self, method: Method, rest: &str, body: Option<Value>) -> Reply {
        self.call_as(&self.ana.session, method, rest, body).await
    }

    pub async fn call_as(
        &self,
        session: &str,
        method: Method,
        rest: &str,
        body: Option<Value>,
    ) -> Reply {
        let path = format!("/v1/t/{}{rest}", self.tenant.slug);
        self.app.call(method, &path, body).session(session).await
    }

    pub async fn get(&self, rest: &str) -> Reply {
        self.call(Method::GET, rest, None).await
    }

    pub async fn post(&self, rest: &str, body: Value) -> Reply {
        self.call(Method::POST, rest, Some(body)).await
    }

    /// Cria e devolve o que foi criado.
    pub async fn add(&self, rest: &str, body: Value) -> Value {
        let reply = self.post(rest, body).await;
        assert_eq!(
            reply.status,
            StatusCode::CREATED,
            "{rest}: {:?}",
            reply.body
        );
        reply.body
    }

    /// Orçamento vazio para o cliente da empresa.
    pub async fn budget(&self, title: &str) -> Value {
        self.add("/budgets", self.heading(title)).await
    }

    pub fn heading(&self, title: &str) -> Value {
        json!({ "customer_id": self.customer["id"], "title": title })
    }

    pub async fn read(&self, budget: &Value) -> Value {
        let reply = self.get(&format!("/budgets/{}", id(budget))).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        reply.body
    }

    /// Salva o conteúdo na revisão que veio com este orçamento.
    pub async fn put(&self, budget: &Value, content: Value) -> Reply {
        let body = json!({ "revision": budget["revision"], "budget": content });
        let rest = format!("/budgets/{}", id(budget));
        self.call(Method::PUT, &rest, Some(body)).await
    }

    pub async fn save(&self, budget: &Value, content: Value) -> Value {
        let reply = self.put(budget, content).await;
        assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
        reply.body
    }

    pub async fn act(&self, budget: &Value, action: &str) -> Reply {
        let rest = format!("/budgets/{}/{action}", id(budget));
        self.call(Method::POST, &rest, None).await
    }

    pub async fn delete(&self, rest: &str) -> Reply {
        self.call(Method::DELETE, rest, None).await
    }

    /// O que foi auditado sobre orçamentos: ação e mudanças.
    pub async fn audited_budgets(&self) -> Vec<(String, Value)> {
        let events = self.app.db.events(self.tenant.id).await;
        events
            .into_iter()
            .filter(|(action, ..)| action.starts_with("budget."))
            .map(|(action, _, changes)| (action, changes))
            .collect()
    }

    /// Orçamentos direto no banco, para testes de quantidade.
    async fn fill(&self, count: i32) {
        let mut tx = self.app.db.context(Some(self.tenant.id), None).await;
        sqlx::query(
            "INSERT INTO budgets (id, tenant_id, number, customer_id, title, search_text)
             SELECT gen_random_uuid(), $1, n, $2::text::uuid, 'Título', 'titulo' || chr(10) || n
             FROM generate_series(1, $3) n",
        )
        .bind(self.tenant.id)
        .bind(id(&self.customer))
        .bind(count)
        .execute(&mut *tx)
        .await
        .unwrap();
        sqlx::query("INSERT INTO budget_counters (tenant_id, last_number) VALUES ($1, $2)")
            .bind(self.tenant.id)
            .bind(count)
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    /// Para o banco de testes não guardar milhares de linhas por execução.
    async fn clear(&self) {
        let mut tx = self.app.db.context(Some(self.tenant.id), None).await;
        sqlx::query("DELETE FROM budgets")
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    /// Enche a empresa até faltarem `left` orçamentos para o limite, roda e esvazia.
    pub async fn near_the_limit<T>(&self, left: i32, run: impl Future<Output = T>) -> T {
        self.fill(20_000 - left).await;
        let result = run.await;
        self.clear().await;
        result
    }
}

/// Os itens dos exemplos: 45,00, 34,90 e 0,13. Somam 80,03.
pub fn three_items() -> Value {
    json!([
        {
            "catalog_item_id": null, "name": "Instalação", "description": "Com material\nincluso",
            "unit": "hora", "quantity": "1.5", "unit_price": "33.33",
            "discount": { "kind": "percent", "value": "10" },
        },
        {
            "catalog_item_id": null, "name": "Suporte", "description": null, "unit": "un",
            "quantity": "2", "unit_price": "19.90",
            "discount": { "kind": "amount", "value": "4.90" },
        },
        {
            "catalog_item_id": null, "name": "Parafuso", "description": null, "unit": "m",
            "quantity": "0.5", "unit_price": "0.25", "discount": null,
        },
    ])
}

/// O que se edita num orçamento lido da API, pronto para mandar de volta.
pub fn content(budget: &Value) -> Value {
    let mut items = budget["items"].clone();
    for item in items.as_array_mut().unwrap() {
        item.as_object_mut().unwrap().remove("total");
    }
    json!({
        "customer_id": budget["customer"]["id"], "title": budget["title"],
        "notes": budget["notes"], "valid_until": budget["valid_until"],
        "discount": budget["discount"], "items": items,
    })
}

pub fn numbers(reply: &Reply) -> Vec<i64> {
    reply.body["items"]
        .as_array()
        .unwrap_or_else(|| panic!("{:?}", reply.body))
        .iter()
        .map(|item| item["number"].as_i64().unwrap())
        .collect()
}

pub const UNKNOWN: &str = "0190a5b0-0000-7000-8000-000000000000";

#[tokio::test]
async fn cria_e_le_de_volta() {
    let desk = Desk::new().await;
    let created = desk.budget("  Reforma   da loja ").await;
    let expected = json!({
        "number": 1, "title": "Reforma da loja", "notes": null, "valid_until": null,
        "customer": { "id": desk.customer["id"], "name": "Cliente", "archived": false },
        "discount": null, "items": [],
        "subtotal": "0.00", "discount_total": "0.00", "total": "0.00",
        "revision": 1, "archived": false,
    });
    for (field, value) in expected.as_object().unwrap() {
        assert_eq!(&created[field], value, "{field}");
    }
    let reply = desk.get(&format!("/budgets/{}", id(&created))).await;
    assert_eq!(reply.body, created);
    for hidden in [desk.tenant.id, desk.ana.user] {
        assert!(!reply.text.contains(&hidden.to_string()));
    }
    assert_eq!(
        desk.audited_budgets().await,
        [("budget.created".to_owned(), json!({ "number": 1 }))]
    );
}

#[tokio::test]
async fn numeros_crescem_e_nao_voltam() {
    let desk = Desk::new().await;
    let mut last = Value::Null;
    for number in 1..=3 {
        last = desk.budget("Título").await;
        assert_eq!(last["number"], number);
    }
    let reply = desk.delete(&format!("/budgets/{}", id(&last))).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(desk.budget("Título").await["number"], 4);
    assert_eq!(Desk::new().await.budget("Título").await["number"], 1);
}

/// Dois pedidos que só seguem depois de os dois pararem nesta trava.
async fn two_at_once(
    desk: &Desk,
    mut gate: sqlx::Transaction<'static, sqlx::Postgres>,
) -> [i64; 2] {
    let send = || desk.post("/budgets", desk.heading("Título"));
    let release = async {
        desk.app.db.wait_blocked(&mut gate, 2).await;
        gate.rollback().await.unwrap();
    };
    let (first, second, ()) = tokio::join!(send(), send(), release);
    let mut found = [&first, &second].map(|reply| {
        assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.body);
        reply.body["number"].as_i64().unwrap()
    });
    found.sort_unstable();
    found
}

#[tokio::test]
async fn dois_ao_mesmo_tempo() {
    let desk = Desk::new().await;
    desk.budget("Título").await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    sqlx::query("SELECT 1 FROM budget_counters FOR UPDATE")
        .execute(&mut *gate)
        .await
        .unwrap();
    assert_eq!(two_at_once(&desk, gate).await, [2, 3]);
}

#[tokio::test]
async fn os_dois_primeiros_da_empresa() {
    let desk = Desk::new().await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    sqlx::query("INSERT INTO budget_counters (tenant_id, last_number) VALUES ($1, 1)")
        .bind(desk.tenant.id)
        .execute(&mut *gate)
        .await
        .unwrap();
    assert_eq!(two_at_once(&desk, gate).await, [1, 2]);
}

#[tokio::test]
async fn recusa_nao_gasta_numero() {
    let desk = Desk::new().await;
    desk.budget("Título").await;
    let unknown = json!({ "customer_id": UNKNOWN, "title": "Título" });
    for (body, field, code) in [
        (desk.heading(" "), "title", "required"),
        (desk.heading(&"a".repeat(121)), "title", "too_long"),
        (unknown, "customer_id", "unknown"),
    ] {
        let reply = desk.post("/budgets", body).await;
        assert_eq!(reply.problem(), (422, "validation"));
        assert_eq!(reply.field_errors()[field], code);
    }
    assert_eq!(desk.budget("Título").await["number"], 2);
}

#[tokio::test]
async fn cliente_de_outra_empresa() {
    let (desk, other) = (Desk::new().await, Desk::new().await);
    let refused = |customer: Value| {
        let body = json!({ "customer_id": customer, "title": "Título" });
        desk.post("/budgets", body)
    };
    let theirs = refused(other.customer["id"].clone()).await;
    let invented = refused(json!(UNKNOWN)).await;
    assert_eq!(theirs.field_errors()["customer_id"], "unknown");
    assert_eq!(theirs.fingerprint(), invented.fingerprint());

    let archive = format!("/customers/{}/archive", id(&desk.customer));
    desk.call(Method::POST, &archive, None).await;
    let archived = refused(desk.customer["id"].clone()).await;
    assert_eq!(archived.field_errors()["customer_id"], "archived");
}

#[tokio::test]
async fn cliente_excluido_enquanto_se_cria() {
    let desk = Desk::new().await;
    let mut gate = desk.app.db.as_owner(&desk.tenant).await;
    sqlx::query("DELETE FROM customers")
        .execute(&mut *gate)
        .await
        .unwrap();
    let release = async {
        desk.app.db.wait_blocked(&mut gate, 1).await;
        gate.commit().await.unwrap();
    };
    let (reply, ()) = tokio::join!(desk.post("/budgets", desk.heading("Título")), release);
    assert_eq!(reply.problem(), (422, "validation"), "{:?}", reply.body);
    assert_eq!(reply.field_errors()["customer_id"], "unknown");
}

#[tokio::test]
async fn busca_e_filtros() {
    let desk = Desk::new().await;
    let joao = with(customer("João D'Ávila"), "document", CPF);
    let joao = desk.add("/customers", joao).await;
    let for_joao = json!({ "customer_id": joao["id"], "title": "Reforma 50%" });
    desk.add("/budgets", for_joao).await;
    let second = desk.budget("Manutenção").await;

    for (query, expected) in [
        ("", vec![2, 1]),
        ("?q=manutencao", vec![2]),
        ("?q=joao", vec![1]),
        ("?q=529.982", vec![1]),
        ("?q=%25", vec![1]),
        ("?q=inexistente", vec![]),
        (&format!("?customer={}", id(&joao)), vec![1]),
        (&format!("?q=manu&customer={}", id(&joao)), vec![]),
        (&format!("?customer={UNKNOWN}"), vec![]),
        ("?archived=true", vec![]),
    ] {
        let reply = desk.get(&format!("/budgets{query}")).await;
        assert_eq!(numbers(&reply), expected, "{query}");
        assert_eq!(reply.body["total"], expected.len(), "{query}");
    }

    // O nome do cliente não é copiado: a busca acha pelo de hoje.
    let renamed = json!({ "revision": 1, "customer": customer("Mercado Azul") });
    let rest = format!("/customers/{}", id(&joao));
    let reply = desk.call(Method::PUT, &rest, Some(renamed)).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    for (query, expected) in [("joao", vec![]), ("azul", vec![1])] {
        let reply = desk.get(&format!("/budgets?q={query}")).await;
        assert_eq!(numbers(&reply), expected, "{query}");
    }
    let found = desk.get("/budgets?q=azul").await;
    let summary = &found.body["items"][0];
    assert_eq!(summary["customer"]["name"], "Mercado Azul");
    assert_eq!(summary["title"], "Reforma 50%");
    assert_eq!(summary["total"], "0.00");

    desk.act(&second, "archive").await;
    assert_eq!(numbers(&desk.get("/budgets").await), [1]);
    assert_eq!(numbers(&desk.get("/budgets?archived=true").await), [2]);
    for query in ["?kind=x", "?customer=abc", "?archived=talvez", "?page=0"] {
        let reply = desk.get(&format!("/budgets{query}")).await;
        assert_eq!(reply.problem(), (422, "validation"), "{query}");
    }
}

#[tokio::test]
async fn numero_exato_vem_primeiro() {
    let desk = Desk::new().await;
    let phone = with(customer("Zé"), "phone", "1212-1212");
    let phone = desk.add("/customers", phone).await;
    desk.fill(12).await;
    let last = json!({ "customer_id": phone["id"], "title": "Título" });
    assert_eq!(desk.add("/budgets", last).await["number"], 13);
    // O 13 é mais novo e tem 12 no telefone do cliente.
    assert_eq!(numbers(&desk.get("/budgets?q=12").await), [12, 13]);
    for q in ["%2312", "n%C2%BA%2012", "N%C2%B012"] {
        let reply = desk.get(&format!("/budgets?q={q}")).await;
        assert_eq!(numbers(&reply), [12], "{q}");
    }
}

#[tokio::test]
async fn lista_do_mais_novo() {
    let desk = Desk::new().await;
    desk.fill(26).await;
    let first = desk.get("/budgets").await;
    assert_eq!(numbers(&first), (2..=26).rev().collect::<Vec<_>>());
    assert_eq!(first.body["total"], 26);
    for page in [2, 99] {
        let reply = desk.get(&format!("/budgets?page={page}")).await;
        assert_eq!(reply.body["page"], 2);
        assert_eq!(numbers(&reply), [1]);
    }
}

/// Todas as rotas de um orçamento, na ordem em que dá para fazer tudo com o mesmo.
fn calls(budget: &Value) -> Vec<(Method, String, Option<Value>)> {
    let one = format!("/budgets/{}", id(budget));
    let update = json!({ "revision": budget["revision"], "budget": content(budget) });
    vec![
        (Method::GET, one.clone(), None),
        (Method::GET, format!("{one}/history"), None),
        (Method::PUT, one.clone(), Some(update)),
        (Method::POST, format!("{one}/duplicate"), None),
        (Method::POST, format!("{one}/archive"), None),
        (Method::POST, format!("{one}/restore"), None),
        (Method::DELETE, one, None),
    ]
}

#[tokio::test]
async fn orcamento_de_outra_empresa_nao_existe() {
    let desk = Desk::new().await;
    let other = desk.app.db.tenant(desk.ana.user).await;
    let created = desk.budget("Título").await;
    let calls = calls(&created);
    for (method, rest, body) in &calls {
        let reply = desk
            .app
            .call(
                method.clone(),
                &format!("/v1/t/{}{rest}", other.slug),
                body.clone(),
            )
            .session(&desk.ana.session)
            .await;
        assert_eq!(reply.problem(), (404, "not-found"), "{method} {rest}");
    }
    for (method, rest, body) in &calls {
        let reply = desk.call(method.clone(), rest, body.clone()).await;
        assert!(reply.status.is_success(), "{method} {rest}: {reply:?}");
    }
    let malformed = desk.get("/budgets/abc").await;
    assert_eq!(malformed.problem(), (404, "not-found"));
}

#[tokio::test]
async fn limite_de_orcamentos() {
    let desk = Desk::new().await;
    let send = || desk.post("/budgets", desk.heading("Título"));
    let (last, refused) = desk
        .near_the_limit(1, async { (send().await, send().await) })
        .await;
    assert_eq!(last.status, StatusCode::CREATED, "{:?}", last.body);
    assert_eq!(refused.problem(), (409, "budget-limit"));
}

#[tokio::test]
async fn leitura_ve_mas_nao_muda() {
    let desk = Desk::new().await;
    let created = desk.budget("Título").await;
    let viewer = desk.app.joins(&desk.tenant, "viewer").await;
    let mut calls = calls(&created);
    calls.push((Method::GET, "/budgets".to_owned(), None));
    calls.push((
        Method::POST,
        "/budgets".to_owned(),
        Some(desk.heading("Outro")),
    ));
    let preview = json!({ "items": [], "discount": null });
    calls.push((Method::POST, "/budgets/preview".to_owned(), Some(preview)));
    let mut refused = 0;
    for (method, rest, body) in calls {
        let reply = desk
            .call_as(&viewer.session, method.clone(), &rest, body)
            .await;
        if method == Method::GET {
            assert_eq!(reply.status, StatusCode::OK, "{rest}: {:?}", reply.body);
        } else {
            assert_eq!(reply.problem(), (403, "forbidden"), "{method} {rest}");
            refused += 1;
        }
    }
    assert_eq!(refused, 7);
    assert_eq!(desk.read(&created).await, created);
}

/// Prende uma linha ou tabela com este comando.
pub async fn hold(conn: &mut PgConnection, sql: &'static str, budget: &Value) {
    sqlx::query(sql)
        .bind(id(budget).parse::<Uuid>().unwrap())
        .execute(conn)
        .await
        .unwrap();
}
