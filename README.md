# MicroSaaS de gestão comercial

Plataforma de gestão comercial para freelancers, autônomos e pequenas empresas: clientes, catálogo de produtos e serviços, orçamentos e propostas comerciais compartilháveis por link.

> **Status:** em construção. Etapa 2 (fundação técnica) concluída localmente; próxima: Etapa 3 (Design System).
>
> - Feito: API Rust/Axum com health checks, erros padronizados e headers de segurança; PostgreSQL com roles separadas e primeira migration; SvelteKit 3 consumindo a API por um BFF com cliente tipado gerado do OpenAPI; CI, workflows de segurança e Dependabot; Dockerfiles e Compose; documentos de segurança.
> - Ainda não verificado: Docker (não instalado na máquina de desenvolvimento) e a primeira execução do CI no GitHub.

## Stack

| Camada | Tecnologias |
|---|---|
| Frontend | Svelte 5, SvelteKit 3, TypeScript 6, Tailwind CSS 4, shadcn-svelte, phosphor-svelte |
| Backend | Rust, Axum, Tokio, SQLx, utoipa (OpenAPI) |
| Banco | PostgreSQL 18 com Row Level Security |
| Infra | Docker Compose, GitHub Actions |

## Documentação

- [Relatório de planejamento (Etapa 1)](docs/planning/etapa-1-relatorio-de-planejamento.md)
- [Decisões arquiteturais (ADRs)](docs/decisions/README.md)
- [Configurar o ambiente de desenvolvimento](docs/setup/ambiente-de-desenvolvimento.md)
- [Segurança: arquitetura, ameaças, checklist e resultados](docs/security/security-architecture.md)
- [Contrato da API (OpenAPI)](docs/api/openapi.json)

## Desenvolvimento

Pré-requisitos e instalação: veja o [guia do ambiente](docs/setup/ambiente-de-desenvolvimento.md).

Resumo (detalhes no guia):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\db-init.ps1   # uma vez: roles e banco
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 migrate
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 serve  # API em :8080
pnpm install
pnpm web:dev                                                                # web em :5173
```

Com Docker: `docker compose up --build` (web em `http://localhost:3000`).

## Licença

Código proprietário, publicado apenas como portfólio. Você pode ler o código e executá-lo localmente para avaliar o trabalho; qualquer outro uso, inclusive comercial, exige autorização. Veja [LICENSE](LICENSE) e a [ADR-0014](docs/decisions/0014-licenca-proprietaria-source-available.md).
