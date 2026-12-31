# Moxeva: gestão comercial

Sistema para freelancers, autônomos e pequenas empresas cuidarem de **clientes, orçamentos e propostas**. A proposta vai por um link: o cliente abre sem cadastro, aprova ou recusa, e a resposta fica registrada para quem enviou.

Projeto de portfólio, feito como um produto de verdade: várias empresas no mesmo sistema, com os dados de cada uma isolados no próprio banco.

![Painel da empresa, com indicadores e o gráfico de valores enviados e aprovados](docs/images/painel.png)

<sub>Todas as imagens usam dados de demonstração.</sub>

## O que ele faz

- **Clientes e catálogo:** contatos, CPF e CNPJ conferidos, produtos e serviços, busca que ignora acentos.
- **Orçamentos:** itens do catálogo ou avulsos, descontos, cálculo exato e numeração por empresa.
- **Propostas:** versões, envio por link, aprovação ou recusa pelo cliente, histórico e PDF com a logo da empresa.
- **Equipe:** convites por e-mail, funções com permissões diferentes e auditoria do que cada pessoa fez.
- **Planos:** três planos com limites de uso. A assinatura é simulada, sem cobrança.
- **Administração:** lista de empresas, troca de plano e suspensão, sem acesso a clientes, valores nem propostas.

## Telas

**A proposta, como o cliente vê pelo link**

![Proposta aberta pelo cliente, com os itens, o total e os botões Aprovar e Recusar](docs/images/proposta-do-cliente.png)

**A edição de um orçamento**

![Edição de um orçamento, com itens, descontos e o total ao lado](docs/images/orcamento.png)

**A administração da plataforma**

![Lista de empresas da administração, com plano, uso e situação](docs/images/administracao.png)

**No celular, com o tema escuro**

<img src="docs/images/celular-tema-escuro.png" alt="Painel da empresa no celular, no tema escuro" width="300">

## Como funciona por dentro

```mermaid
flowchart LR
  N[Navegador] --> W["Site<br/>SvelteKit"]
  W --> A["API<br/>Rust e Axum"]
  A --> B[("PostgreSQL<br/>isolamento por empresa")]
  A --> P["PDF<br/>Typst, dentro da API"]
```

O navegador só fala com o site, que repassa os pedidos à API. As regras de negócio ficam na API, e o isolamento entre empresas é garantido também pelo banco.

| Camada | Tecnologias |
|---|---|
| Site | Svelte 5, SvelteKit 3, TypeScript 6, Tailwind CSS 4, shadcn-svelte |
| API | Rust, Axum, Tokio, SQLx, OpenAPI (utoipa) |
| Banco | PostgreSQL 18 com Row Level Security |
| Testes e entrega | Vitest, Playwright, GitHub Actions, Docker Compose |

## Pontos fortes

- **Isolamento em duas camadas.** A API confere cada acesso, e o Row Level Security do PostgreSQL recusa o que passar por engano ([modelo de dados](docs/architecture/modelo-de-dados.md)).
- **Proposta congelada.** Depois de enviada, ela não muda mais, e um gatilho no banco garante isso ([ADR-0019](docs/decisions/0019-proposta-congelada-e-link-recopiavel.md)).
- **Administração com acesso mínimo.** Quem cuida da plataforma não lê os dados de negócio das empresas, porque o banco não os entrega ([ADR-0020](docs/decisions/0020-administracao-com-acesso-minimo.md)).
- **Contas seguras.** Senhas com Argon2id, sessões guardadas no banco, limite de tentativas e auditoria só com inserção ([arquitetura de segurança](docs/security/security-architecture.md)).
- **Acessível e tolerante a falhas.** Contraste e leitura conferidos por testes automáticos, uso pelo teclado, e os fluxos principais funcionam sem JavaScript.
- **Mais de 2.300 testes automáticos,** da regra de cálculo ao navegador com API e banco reais. Cada mudança também passa por busca de senhas no código e de falhas conhecidas nas dependências.

## Como rodar

No Windows, com Rust, Node.js 24 ou superior, pnpm e PostgreSQL 18 instalados. O [guia do ambiente](docs/setup/ambiente-de-desenvolvimento.md) explica cada passo, da instalação aos testes.

```powershell
Copy-Item .env.example .env   # depois, troque as senhas "troque-me" no arquivo
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\db-init.ps1        # uma vez: cria o banco
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 migrate    # cria as tabelas
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 seed-demo  # conta de demonstração; mostra a senha uma vez
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 serve      # API em http://localhost:8080
```

Em outro terminal:

```powershell
pnpm install
pnpm web:dev   # site em http://localhost:5173
```

Com Docker, depois de preencher o `.env`: `docker compose up --build`, com o site em `http://localhost:3000`.

## Situação

O sistema funciona localmente, com tudo o que está descrito acima. Ele **não está publicado na internet**.

Ficaram fora por enquanto: excluir uma empresa, exportar e anonimizar dados, trocar o e-mail e apagar a conta. Também faltam a cobrança de verdade, a hospedagem e o segundo fator de login, sem o qual a administração se recusa a funcionar em produção. O envio real de e-mail ainda não foi testado: em desenvolvimento, as mensagens viram arquivos numa pasta.

## Documentação

- [O que cada etapa entregou](docs/historico.md)
- [Decisões de arquitetura (ADRs)](docs/decisions/README.md)
- [Modelo de dados e isolamento entre empresas](docs/architecture/modelo-de-dados.md)
- [Segurança: arquitetura](docs/security/security-architecture.md), [ameaças](docs/security/threat-model.md) e [resultados dos testes](docs/security/security-test-results.md)
- [Contrato da API (OpenAPI)](docs/api/openapi.json)
- [Planejamento inicial](docs/planning/etapa-1-relatorio-de-planejamento.md)

## Licença

Código proprietário, publicado apenas como portfólio. Você pode ler o código e executá-lo localmente para avaliar o trabalho; qualquer outro uso, inclusive comercial, exige autorização. Veja [LICENSE](LICENSE) e a [ADR-0014](docs/decisions/0014-licenca-proprietaria-source-available.md).
