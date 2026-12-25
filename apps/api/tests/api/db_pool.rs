//! O pool mantém conexões prontas: abrir uma nova pode demorar mais do que uma visita espera.

use std::time::Duration;

use api::shared::db;
use tokio::{
    io::copy_bidirectional,
    net::{TcpListener, TcpStream},
    sync::mpsc,
    time::{sleep, timeout},
};

use crate::common::{TestDb, options};

const PATIENCE: Duration = Duration::from_secs(30);

#[tokio::test]
async fn conexao_parada_e_trocada_sem_esperar_uma_visita() {
    TestDb::new().await;
    let (opened, mut connections) = mpsc::unbounded_channel();
    // A pausa também é o prazo que o pool tem para abrir a conexão nova: curta demais, este teste
    // falharia só porque o disco está ocupado.
    let pool = db::pool_options(1)
        .acquire_timeout(PATIENCE)
        .idle_timeout(Duration::from_secs(5))
        .after_connect(move |_, _| {
            let _ = opened.send(());
            Box::pin(async { Ok(()) })
        })
        .connect_lazy_with(options());
    drop(pool.acquire().await.unwrap());
    connections.recv().await.unwrap();

    // Daqui em diante ninguém pede uma conexão: se outra abrir, foi o pool que a repôs.
    let replaced = timeout(PATIENCE, connections.recv()).await;
    assert!(replaced.is_ok(), "nenhuma conexão pronta depois da pausa");
}

#[tokio::test]
async fn insiste_ate_o_banco_responder() {
    TestDb::new().await;
    let database = options();
    let (host, port) = (database.get_host().to_owned(), database.get_port());
    let proxy = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = database
        .host("127.0.0.1")
        .port(proxy.local_addr().unwrap().port());
    tokio::spawn(async move {
        // A primeira conexão fica sem resposta, como num banco sobrecarregado.
        let (_silent, _) = proxy.accept().await.unwrap();
        loop {
            let (mut client, _) = proxy.accept().await.unwrap();
            let mut server = TcpStream::connect((host.as_str(), port)).await.unwrap();
            tokio::spawn(async move { copy_bidirectional(&mut client, &mut server).await });
        }
    });
    let pool = db::pool_options(2)
        .acquire_timeout(Duration::from_secs(2))
        .connect_lazy_with(address);

    let answered = timeout(PATIENCE, db::open_ready_connections(&pool)).await;
    assert!(answered.is_ok(), "o banco não respondeu a tempo");
    assert_eq!(pool.size(), 2, "desistiu do banco sem abrir as conexões");
}

/// A página de membros faz dois pedidos ao mesmo tempo, e duas pessoas podem abri-la juntas.
#[tokio::test]
async fn quatro_pedidos_simultaneos_nao_abrem_conexao() {
    TestDb::new().await;
    let pool = db::pool_options(10)
        .acquire_timeout(PATIENCE)
        .connect_lazy_with(options());
    db::open_ready_connections(&pool).await;

    // Uma conexão liberada volta ao pool um instante depois.
    let ready = async {
        while pool.num_idle() < 4 {
            sleep(Duration::from_millis(10)).await;
        }
    };
    let answered = timeout(PATIENCE, ready).await;
    assert!(answered.is_ok(), "{} prontas", pool.num_idle());
    assert_eq!(pool.size(), 4);
}
