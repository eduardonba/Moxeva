# ADR-0009 — Sessões opacas no PostgreSQL

- **Status:** aceita (2026-12-20)

## Contexto
É preciso revogar sessões imediatamente (logout, reset de senha, remoção de membro) e não guardar tokens no navegador fora de cookies HttpOnly.

## Decisão
- Token aleatório de 256 bits, guardado no banco apenas como SHA-256 (`user_sessions.token_hash`).
- Cookie `__Host-sid`: `HttpOnly; Secure; SameSite=Lax; Path=/`.
- Expiração: 7 dias de inatividade e 30 dias absolutos; contas admin, 30 min e 8 h.
- Rotação após login, troca de senha, aceite de convite e mudança de role.
- Sem JWT e sem localStorage.

## Consequências
- Uma consulta indexada por requisição autenticada. Não exige Redis.
