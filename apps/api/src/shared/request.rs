//! De onde veio a requisição: endereço, navegador e identificador.

use std::net::{IpAddr, Ipv6Addr, SocketAddr};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{HeaderMap, header, request::Parts},
};
use uuid::Uuid;

use super::{error::AppError, middleware::REQUEST_ID};

const FORWARDED_FOR: &str = "x-forwarded-for";
const MAX_USER_AGENT_CHARS: usize = 300;

#[derive(Clone, Debug)]
pub struct RequestContext {
    pub ip: IpAddr,
    pub user_agent: Option<String>,
    pub request_id: Option<Uuid>,
}

impl RequestContext {
    /// Chave dos limites por endereço. Em IPv6 conta o bloco /64 inteiro, que costuma pertencer
    /// a uma única conexão: trocar de endereço dentro dele não renova o limite.
    pub fn rate_key(&self) -> String {
        match self.ip {
            IpAddr::V4(ip) => ip.to_string(),
            IpAddr::V6(ip) => {
                let [a, b, c, d, ..] = ip.segments();
                format!("{}/64", Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0))
            }
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for RequestContext {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ConnectInfo(peer) = ConnectInfo::<SocketAddr>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Internal("endereço da conexão ausente"))?;
        Ok(Self {
            ip: client_ip(peer.ip(), &parts.headers),
            user_agent: user_agent(&parts.headers),
            request_id: parts
                .headers
                .get(REQUEST_ID)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| Uuid::parse_str(value).ok()),
        })
    }
}

/// Só o servidor web, que fica na mesma máquina ou na rede interna, pode informar o endereço do
/// navegador. Vindo de fora, o header é ignorado. O servidor web envia um endereço só.
fn client_ip(peer: IpAddr, headers: &HeaderMap) -> IpAddr {
    let peer = peer.to_canonical();
    let forwarded = headers
        .get(FORWARDED_FOR)
        .filter(|_| is_internal(peer))
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<IpAddr>().ok());
    forwarded.map_or(peer, |ip| ip.to_canonical())
}

fn is_internal(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local(),
    }
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(header::USER_AGENT)?;
    let text: String = String::from_utf8_lossy(raw.as_bytes())
        .chars()
        .take(MAX_USER_AGENT_CHARS)
        .collect();
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::net::IpAddr;

    use axum::http::{HeaderMap, HeaderValue, header};

    use super::{FORWARDED_FOR, RequestContext, client_ip, user_agent};

    fn resolve(peer: &str, forwarded: &str) -> String {
        let mut headers = HeaderMap::new();
        headers.insert(FORWARDED_FOR, HeaderValue::from_str(forwarded).unwrap());
        client_ip(peer.parse().unwrap(), &headers).to_string()
    }

    fn rate_key(ip: &str) -> String {
        RequestContext {
            ip: ip.parse::<IpAddr>().unwrap(),
            user_agent: None,
            request_id: None,
        }
        .rate_key()
    }

    #[test]
    fn ip_vem_do_bff_so_em_rede_privada() {
        for peer in ["127.0.0.1", "::1", "10.0.0.5", "::ffff:172.18.0.3"] {
            assert_eq!(resolve(peer, "203.0.113.9"), "203.0.113.9", "{peer}");
        }
        assert_eq!(resolve("198.51.100.7", "203.0.113.9"), "198.51.100.7");
    }

    #[test]
    fn forwarded_for_invalido_usa_o_endereco_da_conexao() {
        for forwarded in ["abc", "1.1.1.1, 2.2.2.2", ""] {
            assert_eq!(resolve("127.0.0.1", forwarded), "127.0.0.1", "{forwarded}");
        }
    }

    #[test]
    fn ipv6_conta_por_bloco_64() {
        assert_eq!(rate_key("2001:db8::1"), rate_key("2001:db8::ffff"));
        assert_ne!(rate_key("2001:db8::1"), rate_key("2001:db8:0:1::1"));
        assert_eq!(resolve("127.0.0.1", "::ffff:203.0.113.9"), "203.0.113.9");
    }

    #[test]
    fn user_agent_e_cortado_em_300() {
        let mut headers = HeaderMap::new();
        let long = "é".repeat(1000);
        headers.insert(
            header::USER_AGENT,
            HeaderValue::from_bytes(long.as_bytes()).unwrap(),
        );
        assert_eq!(user_agent(&headers).unwrap(), "é".repeat(300));
        assert_eq!(user_agent(&HeaderMap::new()), None);
    }
}
