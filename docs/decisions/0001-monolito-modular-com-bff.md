# ADR-0001 — Monólito modular com SvelteKit como BFF

- **Status:** aceita (2026-12-20)

## Contexto
O produto tem frontend SvelteKit e backend Rust. Expor a API diretamente ao navegador exige CORS, amplia a superfície de ataque e complica CSRF e CSP. Microsserviços seriam prematuros.

## Decisão
- Um binário Rust (Axum) organizado em módulos por domínio, e um app SvelteKit.
- O navegador fala apenas com o SvelteKit (origem única). A API Rust fica só na rede interna do Docker.
- `load` e form actions chamam a API no servidor, repassando o cookie de sessão. Uma única rota `src/routes/api/[...path]` faz proxy transparente para chamadas do cliente, sem lógica de negócio.
- Regras de negócio, autorização, validação e persistência ficam exclusivamente no Rust.

## Consequências
- (+) Sem CORS em produção, CSP simples, API não exposta.
- (−) Um salto de rede interno a mais e um proxy para manter.
- Reavaliar um reverse proxy direto para `/api` só com necessidade medida de desempenho.
