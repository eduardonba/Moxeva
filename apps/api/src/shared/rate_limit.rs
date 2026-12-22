//! Limites de tentativas, em memória e com janela fixa.
//!
//! Valem por instância da API: com mais de uma, cada uma conta separado (ver a especificação da
//! Etapa 4, riscos aceitos).

use std::{
    collections::{HashMap, hash_map::Entry},
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use tokio::time::Instant;

/// Limite atingido, com o tempo que falta para a janela acabar.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("tentativas demais")]
pub struct RateLimited {
    pub retry_after: Duration,
}

#[derive(Debug)]
pub struct Limit {
    pub name: &'static str,
    pub max: u32,
    pub window: Duration,
}

impl Limit {
    const fn new(name: &'static str, max: u32, window_secs: u64) -> Self {
        Self {
            name,
            max,
            window: Duration::from_secs(window_secs),
        }
    }
}

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;

/// Senhas erradas da mesma conta, vindas do mesmo endereço.
pub static LOGIN_EMAIL_IP: Limit = Limit::new("login_email_ip", 10, 15 * MINUTE);
pub static LOGIN_IP: Limit = Limit::new("login_ip", 60, 15 * MINUTE);
/// Teto da conta somando todos os endereços. É alto para que ninguém bloqueie outra pessoa.
pub static LOGIN_EMAIL: Limit = Limit::new("login_email", 100, HOUR);
pub static MAIL_EMAIL: Limit = Limit::new("mail_email", 3, HOUR);
pub static MAIL_IP: Limit = Limit::new("mail_ip", 20, HOUR);
pub static TOKEN_IP: Limit = Limit::new("token_ip", 30, 15 * MINUTE);
pub static USER: Limit = Limit::new("user", 300, MINUTE);
pub static PUBLIC_IP: Limit = Limit::new("public_ip", 120, MINUTE);

/// Um contador: o limite, de quem é (e-mail, endereço ou pessoa) e, se houver, um recorte.
pub type Hit<'a> = (&'static Limit, &'a str, &'a str);

type Key = (&'static str, Box<str>, Box<str>);

#[derive(Debug)]
struct Counter {
    started: Instant,
    window: Duration,
    count: u32,
}

impl Counter {
    fn expired(&self, now: Instant) -> bool {
        now.duration_since(self.started) >= self.window
    }
}

#[derive(Debug)]
pub struct RateLimiter {
    counters: Mutex<HashMap<Key, Counter>>,
    max_entries: usize,
}

impl RateLimiter {
    pub fn new(max_entries: usize) -> Self {
        Self {
            counters: Mutex::new(HashMap::new()),
            max_entries,
        }
    }

    /// Conta uma tentativa e recusa a que passar do limite.
    pub fn hit(
        &self,
        limit: &'static Limit,
        subject: &str,
        scope: &str,
    ) -> Result<(), RateLimited> {
        self.hit_all(&[(limit, subject, scope)])
    }

    /// Conta em todos os limites ou em nenhum: se um recusar, os outros não são gastos.
    pub fn hit_all(&self, hits: &[Hit<'_>]) -> Result<(), RateLimited> {
        let now = Instant::now();
        let mut counters = self.lock();
        for (limit, subject, scope) in hits {
            if let Some(counter) = counters.get(&key(limit, subject, scope))
                && !counter.expired(now)
                && counter.count >= limit.max
            {
                return Err(RateLimited {
                    retry_after: counter.window - now.duration_since(counter.started),
                });
            }
        }
        for (limit, subject, scope) in hits {
            let full = counters.len() >= self.max_entries;
            match counters.entry(key(limit, subject, scope)) {
                Entry::Occupied(mut entry) => {
                    let counter = entry.get_mut();
                    if counter.expired(now) {
                        counter.started = now;
                        counter.count = 0;
                    }
                    counter.count += 1;
                }
                // Sem espaço, deixa passar: recusar todo mundo faria o ataque dar certo.
                Entry::Vacant(_) if full => {
                    tracing::warn!(limit = limit.name, "limite de tentativas sem espaço");
                }
                Entry::Vacant(entry) => {
                    entry.insert(Counter {
                        started: now,
                        window: limit.window,
                        count: 1,
                    });
                }
            }
        }
        Ok(())
    }

    /// Devolve tentativas contadas antes de saber o resultado (ex.: login que deu certo).
    pub fn refund(&self, hits: &[Hit<'_>]) {
        let mut counters = self.lock();
        for (limit, subject, scope) in hits {
            if let Entry::Occupied(mut entry) = counters.entry(key(limit, subject, scope)) {
                let counter = entry.get_mut();
                counter.count = counter.count.saturating_sub(1);
                if counter.count == 0 {
                    entry.remove();
                }
            }
        }
    }

    /// Zera um limite de alguém em todos os recortes (ex.: a conta em todos os endereços).
    pub fn clear_subject(&self, limit: &'static Limit, subject: &str) {
        self.lock()
            .retain(|(name, owner, _), _| *name != limit.name || &**owner != subject);
    }

    /// Libera a memória das janelas que já acabaram.
    pub fn sweep(&self) {
        let now = Instant::now();
        self.lock().retain(|_, counter| !counter.expired(now));
    }

    /// Um pânico com a trava presa não corrompe os contadores: seguir é melhor que parar a API.
    fn lock(&self) -> MutexGuard<'_, HashMap<Key, Counter>> {
        self.counters.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn key(limit: &'static Limit, subject: &str, scope: &str) -> Key {
    (limit.name, subject.into(), scope.into())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Duration;

    use tokio::time::advance;

    use super::{LOGIN_EMAIL, LOGIN_EMAIL_IP, LOGIN_IP, RateLimiter};

    const ANA: &str = "ana@x.com";

    fn exhaust(limiter: &RateLimiter, ip: &str) {
        for _ in 0..LOGIN_EMAIL_IP.max {
            limiter.hit(&LOGIN_EMAIL_IP, ANA, ip).unwrap();
        }
    }

    #[tokio::test(start_paused = true)]
    async fn recusa_depois_do_maximo_e_libera_no_fim_da_janela() {
        let limiter = RateLimiter::new(100);
        exhaust(&limiter, "1.1.1.1");
        advance(Duration::from_secs(60)).await;
        let wait = limiter
            .hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1")
            .unwrap_err()
            .retry_after;
        assert_eq!(wait, Duration::from_secs(14 * 60));
        advance(wait).await;
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn contadores_sao_independentes() {
        let limiter = RateLimiter::new(100);
        exhaust(&limiter, "1.1.1.1");
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "2.2.2.2").is_ok());
        assert!(limiter.hit(&LOGIN_EMAIL_IP, "bia@x.com", "1.1.1.1").is_ok());
        assert!(limiter.hit(&LOGIN_IP, ANA, "1.1.1.1").is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn hit_all_nao_gasta_nada_quando_um_limite_recusa() {
        let limiter = RateLimiter::new(100);
        exhaust(&limiter, "1.1.1.1");
        for _ in 0..200 {
            let hits = [(&LOGIN_EMAIL, ANA, ""), (&LOGIN_EMAIL_IP, ANA, "1.1.1.1")];
            assert!(limiter.hit_all(&hits).is_err());
        }
        assert!(limiter.hit(&LOGIN_EMAIL, ANA, "").is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn devolver_libera_uma_tentativa() {
        let limiter = RateLimiter::new(100);
        exhaust(&limiter, "1.1.1.1");
        limiter.refund(&[(&LOGIN_EMAIL_IP, ANA, "1.1.1.1")]);
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_ok());
        assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, "1.1.1.1").is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn limpar_a_conta_zera_todos_os_ips_dela() {
        let limiter = RateLimiter::new(100);
        for ip in ["1.1.1.1", "2.2.2.2"] {
            exhaust(&limiter, ip);
        }
        limiter.clear_subject(&LOGIN_EMAIL_IP, ANA);
        for ip in ["1.1.1.1", "2.2.2.2"] {
            assert!(limiter.hit(&LOGIN_EMAIL_IP, ANA, ip).is_ok());
        }
    }

    #[tokio::test(start_paused = true)]
    async fn memoria_tem_teto() {
        let limiter = RateLimiter::new(2);
        for ip in ["1.1.1.1", "2.2.2.2", "3.3.3.3"] {
            assert!(limiter.hit(&LOGIN_IP, ip, "").is_ok());
        }
        assert_eq!(limiter.lock().len(), 2);

        advance(LOGIN_IP.window).await;
        limiter.sweep();
        assert_eq!(limiter.lock().len(), 0);
        assert!(limiter.hit(&LOGIN_IP, "3.3.3.3", "").is_ok());
        assert_eq!(limiter.lock().len(), 1);
    }
}
