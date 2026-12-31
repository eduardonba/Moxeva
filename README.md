# Moxeva — Gestão comercial

Plataforma de gestão comercial para freelancers, autônomos e pequenas empresas: clientes, catálogo de produtos e serviços, orçamentos e propostas comerciais compartilháveis por link.

> **Status:** em construção. Etapa 5 (módulos comerciais) concluída. Etapa 6 (planos, administração, auditoria e dados pessoais) em andamento: bloco 1, auditoria consultável, concluído ([relatório](docs/planning/etapa-6-bloco-1-decisoes-e-pendencias.md)); bloco 2, planos e limites, concluído ([relatório](docs/planning/etapa-6-bloco-2-decisoes-e-pendencias.md)); bloco 3, administração do Moxeva, programado e à espera da conferência manual ([relatório](docs/planning/etapa-6-bloco-3-decisoes-e-pendencias.md)).
>
> - Etapa 6, bloco 3: área para cuidar das empresas, que mostra plano e uso sem alcançar clientes, valores nem propostas, porque o banco não dá essas colunas a ela; acesso dado só por um comando no servidor, com senha de novo, sessão curta e registro de tudo; para os outros, a resposta é a de uma página que não existe; suspender uma empresa a deixa só ler, conferido na API e por gatilho em cada tabela; não funciona em produção até existir o segundo fator.
> - Etapa 6, bloco 2: três planos com assinatura simulada, sem cobrança; limites de pessoas, clientes ativos e propostas por mês, conferidos na API com a assinatura travada, para dois pedidos juntos não ocuparem a mesma vaga; subir vale na hora, descer só no dia 1º em São Paulo, e nada é apagado; aviso perto do limite, sem perder o que foi digitado; tudo funciona sem JavaScript.
> - Etapa 6, bloco 1: o Dono e o Administrador veem, em frases, o que cada pessoa fez na empresa, com filtros por pessoa, assunto e período; as ações são uma lista fechada, da API ao site, e uma sem frase não compila; consultas em menos de 5 ms com 500 mil registros; histórico do orçamento em tabela própria, copiado por uma migration que confere o resultado e desfaz tudo se algo diferir.
> - Etapa 5, bloco 4: orçamentos e propostas em PDF, gerados pela própria API com Typst, sem serviço externo, rede nem disco; o que se digita nunca vira código do documento; logo conferida pelo conteúdo e refeita pela API, com o mesmo isolamento do resto; geração em fila, com limites por pessoa e por IP; painel com indicadores definidos um a um, calculados na hora e testados, e um gráfico que só carrega quando aparece.
> - Etapa 5, bloco 3: propostas em versões, enviadas por um link que o cliente abre sem cadastro para aprovar ou recusar; o que foi enviado fica congelado, garantido por gatilho no banco; o link guardado só como hash e refeito com uma chave da API; um contexto de Row Level Security em que o link só alcança a própria proposta; respostas simultâneas com um só resultado; histórico de quem viu e respondeu.
> - Etapa 5, bloco 2: orçamentos com itens do catálogo ou avulsos, descontos e cálculo exato, feito só na API; numeração por empresa sem repetição, mesmo com pedidos simultâneos; o que não foi salvo sobrevive a recarregar a página e a entrar de novo; edição simultânea percebida; itens reordenados pelo teclado, com aviso ao leitor de tela; duplicação e histórico.
> - Etapa 5, bloco 1: clientes com contatos, produtos e serviços; busca que ignora acentos, filtros e páginas; CPF e CNPJ conferidos, inclusive o CNPJ com letras; edição simultânea percebida sem perder o que foi digitado; preços em decimal exato, do banco à tela; tudo funciona sem JavaScript.
> - Etapa 4, bloco 3: convites por e-mail com link de uso único, mudança de função, remoção e saída; ninguém dá mais poder do que tem, nem com pedidos simultâneos, e a empresa nunca fica sem Dono; um terceiro contexto de Row Level Security deixa quem tem o link ler só o próprio convite.
> - Etapa 4, bloco 2: criar empresas, alternar entre elas e renomeá-las; isolamento por Row Level Security no PostgreSQL, testado direto no banco; funções e permissões conferidas a cada requisição, com o acesso exigido no tipo de cada rota da API; testes que percorrem todas as rotas com cada função.
> - Etapa 4, bloco 1: cadastro com confirmação de e-mail, login, recuperação e troca de senha, dispositivos conectados; Argon2id, sessões opacas no PostgreSQL, limites de tentativas e auditoria só com inserção; telas que funcionam sem JavaScript; testes de ponta a ponta com navegador, API e banco reais.
> - Etapa 3: tokens de cor, tipografia, espaço e movimento com contraste testado (WCAG AA) nos temas claro e escuro; tema escolhido por cookie, sem piscar; componentes no padrão shadcn-svelte sobre bits-ui; estrutura da área logada responsiva; gráfico carregado sob demanda; catálogo `/dev/ui`; testes de acessibilidade (axe), CSP e largura de tela.
> - Etapa 2: API Rust/Axum com health checks, erros padronizados e headers de segurança; PostgreSQL com roles separadas e primeira migration; SvelteKit 3 consumindo a API por um BFF com cliente tipado gerado do OpenAPI; CI, workflows de segurança e Dependabot; Dockerfiles e Compose; documentos de segurança.
> - Ainda não verificado: o envio real de e-mail. O Docker foi testado na nuvem, mas não na máquina de desenvolvimento. O CodeQL está em pausa até o repositório ficar público, porque a licença dele não permite analisar código privado sem o plano pago.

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
- [Modelo de dados e isolamento entre empresas](docs/architecture/modelo-de-dados.md)
- [Segurança: arquitetura, ameaças, checklist e resultados](docs/security/security-architecture.md)
- [Contrato da API (OpenAPI)](docs/api/openapi.json)

## Desenvolvimento

Pré-requisitos e instalação: veja o [guia do ambiente](docs/setup/ambiente-de-desenvolvimento.md).

Resumo (detalhes no guia):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\db-init.ps1   # uma vez: roles e banco
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 migrate
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 seed-demo  # opcional: conta com dados de demonstração; mostra a senha uma vez
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 serve  # API em :8080
pnpm install
pnpm web:dev                                                                # web em :5173
```

Em modo dev, o catálogo de componentes fica em `http://localhost:5173/dev/ui` (não existe no build de produção).

Com Docker: `docker compose up --build` (web em `http://localhost:3000`).

## Licença

Código proprietário, publicado apenas como portfólio. Você pode ler o código e executá-lo localmente para avaliar o trabalho; qualquer outro uso, inclusive comercial, exige autorização. Veja [LICENSE](LICENSE) e a [ADR-0014](docs/decisions/0014-licenca-proprietaria-source-available.md).
