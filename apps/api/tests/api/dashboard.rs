//! O painel: cada número segue a definição da seção 4.7 da especificação da Etapa 5.
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    budgets::{Desk, content, id, three_items},
    common::MATRIX,
    customers::{customer, with},
    proposal_changes::link_of,
    proposals::day,
};

/// Uma versão enviada, com as datas em dias antes de hoje, em São Paulo.
struct Sent {
    version: i16,
    status: &'static str,
    total: &'static str,
    /// Dia e hora do envio.
    at: (i32, &'static str),
    /// Dia e hora do fim. Sem isto, está enviada.
    closed: Option<(i32, &'static str)>,
    /// Dias que ainda faltam para vencer.
    valid: i32,
}

/// Uma hora em que o dia de São Paulo e o de Londres são o mesmo.
const MORNING: &str = "00:30";
/// Aqui, em Londres já é o dia seguinte.
const NIGHT: &str = "23:30";

fn sent(version: i16, status: &'static str, total: &'static str, days: i32) -> Sent {
    Sent {
        version,
        status,
        total,
        at: (days, MORNING),
        closed: None,
        valid: 5,
    }
}

impl Sent {
    fn closed(mut self, days: i32) -> Self {
        self.closed = Some((days, MORNING));
        self
    }

    fn valid(mut self, days: i32) -> Self {
        self.valid = days;
        self
    }
}

impl Desk {
    async fn dashboard(&self, query: &str) -> Value {
        let reply = self.get(&format!("/dashboard{query}")).await;
        assert_eq!(reply.status, StatusCode::OK, "{query}: {:?}", reply.body);
        reply.body
    }

    /// Orçamento de 45,00 com estas versões, gravadas direto no banco.
    async fn story(&self, versions: impl IntoIterator<Item = Sent>) -> Value {
        let budget = self.offer("Reforma").await;
        for sent in versions {
            self.record(&budget, sent).await;
        }
        budget
    }

    async fn record(&self, budget: &Value, sent: Sent) {
        let sql = "INSERT INTO proposals
               (id, tenant_id, budget_id, version, status, title, valid_until, document, total,
                link_id, link_hash, sent_at, closed_at)
             VALUES ($1, $2, $3::uuid, $4, $5, 'Reforma', app_today() + $6, '{}', $7::numeric,
                     CASE WHEN $5 <> 'canceled' THEN gen_random_uuid() END,
                     CASE WHEN $5 <> 'canceled' THEN sha256($1::text::bytea) END,
                     ((app_today() - $8) + $9::time) AT TIME ZONE 'America/Sao_Paulo',
                     ((app_today() - $10) + $11::time) AT TIME ZONE 'America/Sao_Paulo')";
        let mut tx = self.app.db.as_owner(&self.tenant).await;
        sqlx::query(sql)
            .bind(Uuid::now_v7())
            .bind(self.tenant.id)
            .bind(id(budget))
            .bind(sent.version)
            .bind(sent.status)
            .bind(sent.valid)
            .bind(sent.total)
            .bind(sent.at.0)
            .bind(sent.at.1)
            .bind(sent.closed.map(|(days, _)| days))
            .bind(sent.closed.map(|(_, time)| time))
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    /// Os pontos que não estão zerados: dias antes de hoje, enviado e aprovado.
    async fn drawn(&self, dashboard: &Value) -> Vec<(i32, String, String)> {
        let mut drawn = Vec::new();
        for point in dashboard["points"].as_array().unwrap() {
            let (sent, approved) = (text(&point["sent"]), text(&point["approved"]));
            if (sent, approved) == ("0.00", "0.00") {
                continue;
            }
            let ago: i32 = sqlx::query_scalar("SELECT app_today() - $1::date")
                .bind(text(&point["day"]))
                .fetch_one(&self.app.db.app)
                .await
                .unwrap();
            drawn.push((ago, sent.to_owned(), approved.to_owned()));
        }
        drawn
    }
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn cents(value: &Value) -> i64 {
    text(value).replace('.', "").parse().unwrap()
}

fn amount(count: i64, total: &str) -> Value {
    json!({ "count": count, "total": total })
}

/// Os oito orçamentos do ensaio no banco, no plano do bloco 4.
#[tokio::test]
async fn cada_indicador_segue_a_definicao() {
    let desk = Desk::new().await;
    desk.story([
        sent(1, "expired", "100", 20).closed(10).valid(-11),
        sent(2, "approved", "120", 5).closed(2),
    ])
    .await;
    desk.story([
        sent(1, "rejected", "200", 9).closed(8),
        sent(2, "sent", "210", 3),
    ])
    .await;
    desk.story([sent(1, "sent", "300", 10).valid(-4)]).await;
    desk.story([sent(1, "canceled", "400", 6).closed(5)]).await;
    desk.story([
        sent(1, "rejected", "500", 8).closed(7),
        sent(2, "canceled", "510", 4).closed(3),
    ])
    .await;
    desk.story([sent(1, "approved", "600", 45).closed(40).valid(-35)])
        .await;
    desk.story([sent(1, "approved", "700", 1).closed(0)]).await;
    desk.story([]).await;

    let found = desk.dashboard("").await;
    assert_eq!(found["started"], true);
    assert_eq!(found["customers"], 1);
    // Três valem o que foi aprovado, e os outros cinco, 45,00.
    assert_eq!(found["budgets"], amount(8, "1645.00"));
    assert_eq!(found["open"], amount(1, "210.00"));
    assert_eq!(found["approved"], amount(2, "820.00"));
    assert_eq!(found["closed"], 3);
    assert_eq!(found["conversion"], 67);
    let expected = [
        (10, "300.00", "0.00"),
        (6, "400.00", "0.00"),
        (5, "120.00", "0.00"),
        (4, "510.00", "0.00"),
        (3, "210.00", "0.00"),
        (2, "0.00", "120.00"),
        (1, "700.00", "0.00"),
        (0, "0.00", "700.00"),
    ]
    .map(|(ago, sent, approved)| (ago, sent.to_owned(), approved.to_owned()));
    assert_eq!(desk.drawn(&found).await, expected);
}

#[tokio::test]
async fn vencida_seguida_de_aprovada_conta_uma_vez() {
    let desk = Desk::new().await;
    desk.story([
        sent(1, "expired", "100", 9).closed(5).valid(-6),
        sent(2, "approved", "120", 3).closed(1),
    ])
    .await;
    let found = desk.dashboard("").await;
    assert_eq!(found["closed"], 1);
    assert_eq!(found["conversion"], 100);
}

/// Alguém percebeu hoje que venceu há 40 dias: não é um resultado destes 30.
#[tokio::test]
async fn vencida_conta_no_dia_em_que_venceu() {
    let desk = Desk::new().await;
    for status in ["sent", "expired"] {
        let closed = |sent: Sent| {
            if status == "sent" {
                sent
            } else {
                sent.closed(0)
            }
        };
        desk.story([closed(sent(1, status, "100", 50)).valid(-40)])
            .await;
        desk.story([closed(sent(1, status, "100", 50)).valid(-20)])
            .await;
    }
    let found = desk.dashboard("").await;
    assert_eq!(
        (&found["closed"], &found["conversion"]),
        (&json!(2), &json!(0))
    );
    assert_eq!(desk.dashboard("?period=90d").await["closed"], 4);
}

#[tokio::test]
async fn sem_encerrados_a_taxa_e_vazia() {
    let desk = Desk::new().await;
    desk.story([sent(1, "sent", "100", 1)]).await;
    desk.story([sent(1, "canceled", "100", 2).closed(1)]).await;
    let found = desk.dashboard("").await;
    assert_eq!(found["conversion"], Value::Null);
    assert_eq!(found["closed"], 0);
    desk.story([sent(1, "rejected", "100", 2).closed(1)]).await;
    let found = desk.dashboard("").await;
    assert_eq!(found["conversion"], 0);
    assert_eq!(found["closed"], 1);
}

#[tokio::test]
async fn cartoes_sao_a_soma_do_grafico() {
    let desk = Desk::new().await;
    for (days, total) in [
        (0, "0.01"),
        (20, "10.10"),
        (29, "200.20"),
        (30, "3000.30"),
        (89, "40000.40"),
        (90, "500000.50"),
        (330, "6000000.60"),
        (400, "70000000.70"),
    ] {
        let sent = sent(1, "approved", total, days).closed(days);
        desk.story([sent.valid(1 - days)]).await;
    }
    for (query, count, total) in [
        ("", 3, "210.31"),
        ("?period=30d", 3, "210.31"),
        ("?period=90d", 5, "43211.01"),
        ("?period=12m", 7, "6543212.11"),
    ] {
        let found = desk.dashboard(query).await;
        assert_eq!(found["approved"], amount(count, total), "{query}");
        let points = found["points"].as_array().unwrap();
        for side in ["approved", "sent"] {
            let sum: i64 = points.iter().map(|point| cents(&point[side])).sum();
            assert_eq!(sum, cents(&json!(total)), "{query} {side}");
        }
    }
}

#[tokio::test]
async fn dia_de_sao_paulo() {
    let desk = Desk::new().await;
    // 23:30 em São Paulo é 02:30 do dia seguinte em UTC.
    let mut late = sent(1, "approved", "100", 0).valid(1);
    late.at = (3, NIGHT);
    late.closed = Some((2, NIGHT));
    desk.story([late]).await;
    // O último instante fora do período, e o primeiro dentro.
    let mut outside = sent(1, "approved", "1000", 40).valid(-20);
    outside.closed = Some((30, NIGHT));
    desk.story([outside]).await;
    let mut first = sent(1, "approved", "20", 40).valid(-20);
    first.closed = Some((29, "00:00"));
    desk.story([first]).await;
    let found = desk.dashboard("").await;
    let expected = [
        (29, "0.00", "20.00"),
        (3, "100.00", "0.00"),
        (2, "0.00", "100.00"),
    ]
    .map(|(ago, sent, approved)| (ago, sent.to_owned(), approved.to_owned()));
    assert_eq!(desk.drawn(&found).await, expected);
}

/// O mesmo limite, para os orçamentos criados: o último instante fora, e o primeiro dentro.
#[tokio::test]
async fn orcamento_criado_conta_no_dia_de_sao_paulo() {
    let desk = Desk::new().await;
    for (days, time) in [(30, NIGHT), (29, "00:00")] {
        let budget = desk.offer("Reforma").await;
        let mut tx = desk.app.db.as_owner(&desk.tenant).await;
        sqlx::query(
            "UPDATE budgets
             SET created_at = ((app_today() - $2) + $3::time) AT TIME ZONE 'America/Sao_Paulo'
             WHERE id = $1::uuid",
        )
        .bind(id(&budget))
        .bind(days)
        .bind(time)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }
    assert_eq!(desk.dashboard("").await["budgets"], amount(1, "45.00"));
}

#[tokio::test]
async fn pontos_de_cada_periodo() {
    let desk = Desk::new().await;
    let today = day(&desk, 0).await;
    for (query, step) in [("30d", "day"), ("90d", "week"), ("12m", "month")] {
        let found = desk.dashboard(&format!("?period={query}")).await;
        let points = found["points"].as_array().unwrap();
        let days: Vec<_> = points.iter().map(|point| text(&point["day"])).collect();
        for point in points {
            assert_eq!(
                (text(&point["sent"]), text(&point["approved"])),
                ("0.00", "0.00")
            );
        }
        assert!(days.is_sorted() && *days.last().unwrap() <= today.as_str());
        match step {
            "day" => {
                assert_eq!(days.len(), 30);
                assert_eq!(days[0], day(&desk, -29).await);
                assert_eq!(days[29], today);
            }
            "week" => {
                assert!((13..=14).contains(&days.len()), "{}", days.len());
                assert_eq!(days[0], day(&desk, -89).await);
                for monday in &days[1..] {
                    let weekday: i32 =
                        sqlx::query_scalar("SELECT extract(isodow FROM $1::date)::integer")
                            .bind(monday)
                            .fetch_one(&desk.app.db.app)
                            .await
                            .unwrap();
                    assert_eq!(weekday, 1, "{monday}");
                }
            }
            _ => {
                assert_eq!(days.len(), 12);
                assert!(days.iter().all(|day| day.ends_with("-01")), "{days:?}");
                assert_eq!(days[11][..7], today[..7]);
            }
        }
    }
    let reply = desk.get("/dashboard?period=7d").await;
    assert_eq!(reply.problem(), (422, "validation"));
}

#[tokio::test]
async fn aprovado_vale_o_que_foi_aprovado() {
    let desk = Desk::new().await;
    let budget = desk.offer("Reforma").await;
    let (proposal, _) = desk.sent(&budget).await;
    let data = with(content(&budget), "items", three_items());
    desk.save(&budget, data).await;
    let found = desk.dashboard("").await;
    assert_eq!(found["budgets"], amount(1, "80.03"));
    assert_eq!(found["open"], amount(1, "45.00"));
    desk.answers(&proposal, "approved", None).await;
    let found = desk.dashboard("").await;
    assert_eq!(found["budgets"], amount(1, "45.00"));
    assert_eq!(found["approved"], amount(1, "45.00"));
    assert_eq!(found["open"], amount(0, "0.00"));
}

#[tokio::test]
async fn arquivados_continuam_contando() {
    let desk = Desk::new().await;
    let budget = desk.story([sent(1, "approved", "100", 2).closed(1)]).await;
    let before = desk.dashboard("").await;
    assert_eq!(
        desk.act(&budget, "archive").await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(desk.dashboard("").await, before);
    // Um cliente arquivado sai da conta de clientes, e só dela.
    let rita = desk.add("/customers", customer("Rita")).await;
    assert_eq!(desk.dashboard("").await["customers"], 2);
    let archive = format!("/customers/{}/archive", id(&rita));
    let reply = desk.call(Method::POST, &archive, None).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{:?}", reply.body);
    assert_eq!(desk.dashboard("").await, before);
}

#[tokio::test]
async fn atividades_recentes() {
    let desk = Desk::new().await;
    let one = desk.offer("Do cliente").await;
    let (first, old) = desk.sent(&one).await;
    let body = json!({ "token": old.expose() });
    let viewed = desk.app.post("/v1/public/proposals/viewed", body).await;
    assert_eq!(viewed.status, StatusCode::NO_CONTENT);
    let token = link_of(&desk.on(&first, "link", None).await);
    let body = json!({
        "token": token.expose(), "decision": "approved", "name": "Maria", "note": null,
    });
    let reply = desk.app.post("/v1/public/proposals/answer", body).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.body);
    let two = desk.offer("Da empresa").await;
    let (second, _) = desk.sent(&two).await;
    desk.answers(&second, "rejected", None).await;
    let three = desk.offer("Cancelada").await;
    let (third, _) = desk.sent(&three).await;
    desk.on(&third, "cancel", None).await;
    desk.draft(&three).await;

    let found = desk.dashboard("").await;
    let found = found["activities"].as_array().unwrap();
    let none = Value::Null;
    let expected = [
        ("sent", &three, &third["id"], 3, false),
        ("created", &three, &none, 3, false),
        ("rejected", &two, &second["id"], 2, true),
        ("sent", &two, &second["id"], 2, false),
        ("created", &two, &none, 2, false),
        ("approved", &one, &first["id"], 1, false),
        ("viewed", &one, &first["id"], 1, false),
        ("sent", &one, &first["id"], 1, false),
        ("created", &one, &none, 1, false),
    ];
    assert_eq!(found.len(), expected.len());
    for (found, (kind, budget, proposal, number, by_company)) in found.iter().zip(expected) {
        let expected = json!({
            "kind": kind, "budget_id": budget["id"], "proposal_id": proposal, "number": number,
            "customer": "Cliente", "by_company": by_company, "at": found["at"],
        });
        assert_eq!(*found, expected);
        assert!(found["at"].is_string());
    }

    for _ in 0..2 {
        desk.budget("Mais um").await;
    }
    let found = desk.dashboard("").await;
    let found = found["activities"].as_array().unwrap();
    assert_eq!(found.len(), 10);
    assert_eq!(
        (&found[0]["kind"], &found[0]["number"]),
        (&json!("created"), &json!(5))
    );
    // A mais antiga saiu.
    assert_eq!(
        (&found[9]["kind"], &found[9]["number"]),
        (&json!("sent"), &json!(1))
    );
}

#[tokio::test]
async fn painel_so_da_propria_empresa() {
    let (desk, other) = (Desk::new().await, Desk::new().await);
    desk.story([sent(1, "approved", "100", 2).closed(1)]).await;
    let before = desk.dashboard("?period=12m").await;
    let budget = other.story([sent(1, "rejected", "999", 2).closed(1)]).await;
    other.sent(&budget).await;
    other.add("/customers", customer("Rita")).await;
    assert_eq!(desk.dashboard("?period=12m").await, before);

    let reply = other
        .call_as(&desk.ana.session, Method::GET, "/dashboard", None)
        .await;
    assert_eq!(reply.problem(), (404, "not-found"));
    for (role, _) in MATRIX {
        let person = desk.app.joins(&desk.tenant, role).await;
        let reply = desk.call_as(&person.session, Method::GET, "/dashboard?period=12m", None);
        assert_eq!(reply.await.body, before, "{role}");
    }
}

#[tokio::test]
async fn empresa_nova() {
    let desk = Desk::new().await;
    let found = desk.dashboard("").await;
    assert_eq!(found["points"].as_array().unwrap().len(), 30);
    let expected = json!({
        "started": false, "customers": 1, "budgets": amount(0, "0.00"),
        "open": amount(0, "0.00"), "approved": amount(0, "0.00"), "closed": 0,
        "conversion": null, "points": found["points"], "activities": [],
    });
    assert_eq!(found, expected);
    let budget = desk.budget("Excluído").await;
    let reply = desk.delete(&format!("/budgets/{}", id(&budget))).await;
    assert_eq!(reply.status, StatusCode::NO_CONTENT);
    assert_eq!(
        desk.dashboard("").await,
        with(expected, "started", json!(true))
    );
}
