# ADR-0013 — Desenvolvimento nativo no Windows, Docker depois

- **Status:** aceita (2026-12-20)
- **Substitui:** [ADR-0012](0012-ambiente-wsl2.md)

## Contexto
A ADR-0012 previa WSL2 + Docker Desktop desde o início. O WSL só era necessário por causa do desempenho do Docker com pastas do Windows. O responsável pelo projeto preferiu começar sem Docker e adotá-lo depois.

## Decisão
- Desenvolvimento local **nativo no Windows**: Rust via rustup (toolchain MSVC + Visual Studio Build Tools), PostgreSQL 18 instalado como serviço do Windows, Node 24 + pnpm.
- As roles do banco (`app_owner`, `app_user`, `app_admin`) são criadas por um script versionado em `database/init/`, igual ao que o container usará.
- Dockerfiles e `compose.yaml` continuam no escopo da Etapa 2, mas a verificação de `docker compose up --build` fica para quando o Docker for instalado.
- O CI do GitHub Actions roda em Linux desde o início e valida o caminho de produção (testes Rust com PostgreSQL em container de serviço).

## Consequências
- (+) Começo imediato, sem reinicialização nem WSL.
- (−) Diferenças entre Windows e Linux (caminhos, permissões, fins de linha) aparecem só no CI ou no Docker. Mitigação: `.gitattributes` com LF, caminhos sempre relativos, CI obrigatório nos PRs.
- (−) O PostgreSQL local fica rodando como serviço do Windows e é configurado manualmente uma vez.
