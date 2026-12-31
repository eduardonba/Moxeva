# Etapa 6, bloco 2 — Planos, assinatura simulada e limites: plano de implementação

> **Situação:** **aprovado em 2026-12-30**, com as [quatro recomendações do fim](#escolhas). A programação começou no mesmo dia, a partir de `6ba65fa`, e o resultado foi aprovado em 2026-12-31. A migration, as disputas pela última vaga e as consultas foram ensaiadas num banco temporário, já apagado ([resultados](#ensaio-no-banco)).
>
**Só quer ver o que foi escolhido?** Vá direto às [escolhas](#escolhas) e ao [que acontece com quem já usa](#o-que-acontece-com-quem-já-usa).

**Objetivo:** cada empresa tem um plano, com limites de pessoas, clientes e propostas por mês que a API faz valer, e o Dono troca de plano sozinho, sem cobrança.

**Arquitetura:** uma migration cria `plans` e `subscriptions`, dá uma assinatura no Grátis a cada empresa e faz toda empresa nova nascer com a dela. Um módulo novo, `billing`, mostra e troca o plano e tem a única função que confere limites. Clientes, convites e propostas a chamam dentro da própria transação, com a linha da assinatura travada. A troca marcada para o dia 1º é calculada na leitura, sem tarefa agendada.

**Stack:** a da Etapa 5. **Nenhuma biblioteca nova.**

**Especificação:** [etapa-6-administracao-e-assinaturas.md](../specs/etapa-6-administracao-e-assinaturas.md), seções 3, 4 (itens 1, 2 e 11), 5.1, 6 (`billing.manage`), 7.1 (`plans` e `subscriptions`), 8, 9, 10.3, 10.4, 11, 12 (**bloco 2**) e 13, e as decisões 1 a 3.

**Depende de:** bloco 1, na `main` desde `b28d83c`. Os nomes de arquivos, tabelas e funções foram conferidos em `51b880e`.

## O que acontece com quem já usa

| Situação | O que muda |
|---|---|
| Empresa que já existe | Passa ao **Grátis** no dia em que o banco for atualizado. Nenhum dado é alterado |
| Já passa de um limite: por exemplo, 3 pessoas ou 60 clientes ativos | **Ninguém sai, e nada é apagado, bloqueado nem escondido.** Todos entram, leem, editam, respondem e arquivam. Só não dá para acrescentar mais daquilo: outra pessoa, outro cliente, outra proposta nova. Os outros limites não são afetados |
| Como voltar a acrescentar | Subir de plano, que vale na hora e não custa nada; ou voltar para baixo do limite, arquivando clientes ou removendo pessoas; ou, nas propostas, esperar o dia 1º |
| Propostas que já estão com clientes | Continuam abrindo e recebendo resposta. Uma versão nova do mesmo orçamento também não gasta outra |
| Convites já enviados | Continuam valendo. Sem vaga na hora de aceitar, a pessoa lê que deve falar com quem convidou, e o convite não se perde |
| Conta de demonstração | Fica no Grátis e, do jeito que é criada, cabe nele: 1 pessoa, 4 clientes e 4 propostas enviadas |

## Restrições globais

- Valem as dos planos da Etapa 5, blocos [1](etapa-5-bloco-1-plano.md#restrições-globais), [2](etapa-5-bloco-2-plano.md#restrições-globais), [3](etapa-5-bloco-3-plano.md#restrições-globais) e [4](etapa-5-bloco-4-plano.md#restrições-globais): SQL só por macros em `src/`, sem `unwrap` fora de testes, textos em português, só tokens de estilo do projeto, nunca `tenant_id` nem `user_id` em corpo, resposta ou endereço.
- **Limite se confere na API, nunca só na tela.** A tela avisa; quem recusa é a API.
- **Conferir e gravar são a mesma transação**, com a linha de `subscriptions` travada.
- **A assinatura é sempre a última trava.** Quem já prende empresa, orçamento, proposta ou cliente só depois prende a assinatura, e ninguém faz o contrário. É o que impede dois pedidos de esperarem um pelo outro para sempre.
- Ler, editar, arquivar, excluir, cancelar e responder **nunca** conferem limite.
- Mês e dia 1º são os de São Paulo, e quem os calcula é o banco, com `app_today()`.
- Conferir um limite: até **10 ms** no banco, com 10 mil clientes e 20 mil orçamentos.
- Toda tela com preço traz o texto "Assinatura de demonstração. Nada será cobrado."
- WCAG 2.2 AA nos dois temas, a partir de 375 px. **Tudo neste bloco funciona sem JavaScript.**
- Uma suíte pesada por vez. Um commit por tarefa, na ramificação do bloco, que só entra na `main` depois da conferência.

## Foco da revisão

Seis situações que machucam quem usa e que um teste comum deixaria passar:

1. **A migration termina sem erro e nenhuma empresa ganha assinatura.** É a mesma armadilha do bloco 1: a dona das tabelas também não enxerga as empresas. Tarefa 1.
2. **Duas pessoas ocupam a última vaga ao mesmo tempo.** Sem a trava, no ensaio, as duas entraram, nos três limites. Tarefa 3.
3. **O Dono sobe de plano enquanto alguém cadastra um cliente, e o cadastro falha com "Erro interno".** Travar a assinatura e ler o plano numa consulta só devolve zero linhas nesse caso. Precisam ser duas. Tarefa 3.
4. **Uma empresa acima do limite não consegue corrigir um telefone, arquivar um cliente ou enviar a versão 2.** O limite só vale para o que acrescenta. Tarefa 3.
5. **Às 21h01 do dia 31, a contagem já recomeçou**, ou o plano já desceu, porque alguém usou o relógio de Londres. Tarefas 2 e 3.
6. **Alguém acha que vai pagar R$ 39.** Tarefa 4.

## Diferenças em relação à especificação

**Não combina com o que já existe**

- **"10.000 clientes ativos" no plano Equipe não é bem verdade.** O teto técnico de hoje, também de 10.000, conta os arquivados. Com 9.000 ativos e 1.000 arquivados, a empresa é recusada antes do limite do plano. O plano mantém o teto e muda o texto da tela. [Escolha 1](#escolhas).
- **Vendas e Leitura não entram em Configurações**, e a especificação diz que todo membro vê o plano e o uso. O endereço continua `/configuracoes/plano`, mas o caminho até ele precisa ser outro. [Escolha 2](#escolhas).
- **"Convite em aberto", no código, inclui os vencidos.** Para o limite de pessoas, um convite vencido não ocupa vaga, como a especificação já supõe ao conferir de novo no reenvio. O teto de 50 convites em aberto, que conta os vencidos, continua. Se errado: uma condição na contagem.

**Mudei para ficar mais simples ou mais exato**

- **`next_plan_at` vira `next_plan_on`, do tipo `date`.** A troca é sempre à meia-noite do dia 1º em São Paulo, e um dia não deixa dúvida de fuso. Se errado: uma coluna.
- **`started_at` fica de fora**, e entra `created_at`, como nas outras tabelas. Nada o usaria, e a data de cada troca está na auditoria. Se errado: uma coluna.
- **Um erro a mais, `no-seat`,** para quem aceita um convite sem vaga. `plan-limit` traria o plano e os números de uma empresa em que a pessoa ainda não entrou. Se errado: um tipo de erro.
- **`limit` ganhou `largest`,** acrescentado durante a programação: diz que não há plano maior. Sem ele, a tela mandaria quem já está no Equipe "mudar de plano", o que não ajudaria. Se errado: um campo do contrato.
- **A página do plano não tem a trilha "Configurações > Plano",** e a pergunta de descer não fala das propostas. A página é um item do menu, e nem todos abrem Configurações; e a contagem de propostas recomeça no mesmo dia 1º em que a descida vale. Se errado: um texto e um componente.
- **Preço, nome e limites moram só no banco.** O código não repete a lista de planos: mudar um é uma migration. Se errado: uma lista no Rust, como a das funções.

**Decisões que a especificação deixa em aberto**

- **O primeiro envio de um orçamento é sempre o da versão 1.** Só cabe um rascunho por orçamento, ele é sempre a última versão, e uma proposta enviada não se exclui. Por isso, contar propostas do mês é contar versões 1 enviadas no mês, com um índice próprio. Se errado: uma consulta e um índice.
- **Ao aceitar um convite, conta só quem já entrou.** Se o plano diminuiu e há mais convites que vagas, entra quem aceitar primeiro. Se errado: uma condição.
- **Reenviar um convite acima do limite é recusado**, porque o link novo não serviria. No limite exato, o convite reenviado usa a própria vaga. Se errado: uma condição.
- **Pedir o plano atual desiste da troca marcada.** Uma segunda descida substitui a primeira. Se errado: uma condição.
- **Descer de plano no próprio dia 1º vale no dia 1º seguinte.** Se errado: uma expressão.
- **A virada do dia 1º não cria uma linha na auditoria**, porque nada roda nesse momento. A linha é a do dia em que o Dono marcou a troca, e ela diz a data. Se errado: uma tarefa agendada.
- **As três ações novas entram no assunto "Empresa"** da auditoria. Se errado: um assunto a mais no filtro.
- **O teto técnico é conferido antes do limite do plano.** No plano Equipe, com 10.000 clientes, sugerir outro plano não ajudaria. Se errado: a ordem de duas linhas.
- **Se a consulta do uso falhar, a tela de cadastro abre sem o aviso.** O aviso é uma ajuda, e a API confere de qualquer jeito. Se errado: a página de erro.

**Risco aceito, além dos da seção 10.4:** trocar o cliente de um orçamento já enviado e mandar uma versão nova não gasta proposta. Rende pouco: cancela a proposta anterior, e cada orçamento tem no máximo 20 versões.

---

## Ensaio no banco

Feito em 2026-12-30, num PostgreSQL 18.7 temporário, já apagado, com todas as migrations de `51b880e`. Os dados foram inventados: **o banco de desenvolvimento não foi tocado nem lido**.

**A migration**

| Ensaiado | Resultado |
|---|---|
| Sem suspender o `FORCE` de `tenants` | Recusada: "a migration não enxerga todas as empresas", e nada criado |
| Estragada para deixar empresas de fora | Recusada: "há empresa sem assinatura", e tudo desfeito, com o `FORCE` ligado |
| A deste plano, com 3 empresas, uma delas com 10 mil clientes e 20 mil propostas | Todas no Grátis. 0,06 s |
| Desfazer e refazer | Uma assinatura por empresa de novo |
| **Os testes atuais da API, sem mudar o código, no banco já atualizado** | Dos 436 de integração, 433 passam. Os 3 que falham são inventários: tabela sem RLS, tabela sem caso de isolamento e permissão que o código não conhece. A Tarefa 1 os atualiza |

O último item diz que a API antiga funciona com o banco novo. Se for preciso voltar atrás no código, não é preciso desfazer o banco.

**As regras das tabelas**

| Ensaiado, como `app_user` | Resultado |
|---|---|
| Ler sem contexto; com o de uma empresa | Nada; só a dela |
| Mudar o plano de outra empresa | Zero linhas |
| Criar assinatura já no Equipe; criar para outra empresa; excluir; mudar `provider`; mudar um plano | Tudo recusado |
| Troca marcada para o dia 15; plano que não existe | Recusado |
| Criar uma empresa | Nasce no Grátis, `simulated` |
| Troca marcada para amanhã, hoje e ontem | Vale o plano antigo, o novo e o novo |
| 23h59min59s de 31/12 e 0h de 1º/01, em São Paulo | Dezembro e janeiro |

**Dois ao mesmo tempo, com uma vaga só**

| Limite | Com a trava | Sem a trava |
|---|---|---|
| Clientes (o 50º) | Um entra, o outro é recusado | **Os dois entram** |
| Pessoas (a 2ª) | Um entra, o outro é recusado | **Os dois entram** |
| Propostas do mês | Uma entra, a outra é recusada | **As duas entram** |

| Outras disputas | Resultado |
|---|---|
| Subir de plano durante um cadastro, com trava e plano na mesma consulta | **Zero linhas**: o cadastro falharia com erro interno |
| O mesmo, em duas consultas | O plano novo, com o limite novo |
| Desarquivar um cliente e cadastrar outro com o mesmo documento | O segundo é recusado por documento repetido. Nenhum fica esperando para sempre |
| Cadastrar um cliente enquanto alguém prende a empresa, como ao mudar os dados dela | Não espera: 1,6 ms |

**Tempo**, na empresa com 20 pessoas, 10 mil clientes e 20 mil propostas, 1.679 delas no mês. A meta é 10 ms:

| Consulta | Sem índice novo | Deste plano |
|---|---:|---:|
| Clientes ativos | 2,6 a 2,7 ms | O mesmo: não precisa de índice |
| Propostas do mês | 23,8 a 23,9 ms | 3,8 a 3,9 ms |
| Pessoas e convites | 0,1 ms | O mesmo |
| Plano e os três usos de uma vez, para a tela | — | 6,7 a 6,8 ms |

**Não ensaiado:** o código da API e do site, que não existe ainda; o tempo com muitos cadastros simultâneos na mesma empresa; o banco de desenvolvimento ([Tarefa 6](#task-6-ponta-a-ponta-medidas-e-o-banco-de-desenvolvimento)).

## A migration

`database/migrations/20261231000001_subscriptions.up.sql`, ensaiada como está. Se a data mudar, o nome precisa continuar depois de `20261230000001_audit`.

```sql
-- Planos, assinatura simulada e limites (especificação da Etapa 6, seções 5.1, 6 e 7).

-- Igual para todas as empresas, e por isso sem RLS. A API só lê: um plano muda por migration.
CREATE TABLE plans (
  key text PRIMARY KEY CHECK (key ~ '^[a-z]{1,20}$'),
  name text NOT NULL UNIQUE CHECK (char_length(name) BETWEEN 1 AND 40),
  price_monthly numeric(14, 2) NOT NULL CHECK (price_monthly >= 0),
  max_members integer NOT NULL CHECK (max_members > 0),
  max_customers integer NOT NULL CHECK (max_customers > 0),
  -- Vazio: sem limite do plano.
  max_proposals_month integer CHECK (max_proposals_month > 0),
  -- Do menor para o maior: é o que diz se uma troca sobe ou desce.
  position smallint NOT NULL UNIQUE
);
INSERT INTO plans VALUES
  ('free', 'Grátis', 0, 2, 50, 10, 1),
  ('professional', 'Profissional', 39, 5, 1000, 100, 2),
  ('team', 'Equipe', 99, 20, 10000, NULL, 3);

-- O plano que vale hoje. A troca marcada passa a valer sozinha, sem tarefa agendada.
CREATE FUNCTION current_plan(plan_key text, next_plan_key text, next_plan_on date) RETURNS text
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT CASE WHEN next_plan_on <= app_today() THEN next_plan_key ELSE plan_key END
$$;

CREATE TABLE subscriptions (
  tenant_id uuid PRIMARY KEY REFERENCES tenants ON DELETE CASCADE,
  plan_key text NOT NULL DEFAULT 'free' REFERENCES plans,
  next_plan_key text REFERENCES plans,
  -- Dia em São Paulo.
  next_plan_on date CHECK (extract(day FROM next_plan_on) = 1),
  -- Nada é cobrado. Um provedor de verdade muda esta lista.
  provider text NOT NULL DEFAULT 'simulated' CHECK (provider = 'simulated'),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK ((next_plan_key IS NULL) = (next_plan_on IS NULL)),
  CHECK (next_plan_key <> plan_key)
);

-- Com FORCE, a dona das tabelas não enxerga as empresas: a cópia terminaria sem erro e vazia.
-- Vale só até o fim desta transação.
ALTER TABLE tenants NO FORCE ROW LEVEL SECURITY;
INSERT INTO subscriptions (tenant_id) SELECT id FROM tenants;
DO $$
BEGIN
  IF row_security_active('tenants') OR row_security_active('subscriptions') THEN
    RAISE EXCEPTION 'a migration não enxerga todas as empresas';
  END IF;
  IF (SELECT count(*) FROM tenants) <> (SELECT count(*) FROM subscriptions) THEN
    RAISE EXCEPTION 'há empresa sem assinatura';
  END IF;
END;
$$;
ALTER TABLE tenants FORCE ROW LEVEL SECURITY;

-- Toda empresa nasce com assinatura, seja quem for que a crie. Roda como quem a cria.
CREATE FUNCTION start_subscription() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
  INSERT INTO subscriptions (tenant_id) VALUES (NEW.id);
  RETURN NULL;
END;
$$;
CREATE TRIGGER tenants_subscription AFTER INSERT ON tenants
  FOR EACH ROW EXECUTE FUNCTION start_subscription();
CREATE TRIGGER subscriptions_updated_at BEFORE UPDATE ON subscriptions
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE subscriptions ENABLE ROW LEVEL SECURITY;
ALTER TABLE subscriptions FORCE ROW LEVEL SECURITY;
CREATE POLICY subscriptions_active ON subscriptions TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));

GRANT EXECUTE ON FUNCTION current_plan(text, text, date) TO app_user;
GRANT SELECT ON plans TO app_user;
-- Ao criar, só a empresa: o plano é sempre o padrão.
GRANT SELECT, INSERT (tenant_id), UPDATE (plan_key, next_plan_key, next_plan_on)
  ON subscriptions TO app_user;

-- Os orçamentos enviados pela primeira vez no mês. O primeiro envio é sempre o da versão 1.
CREATE INDEX proposals_first_sent_idx ON proposals (tenant_id, sent_at) WHERE version = 1;

INSERT INTO permissions (key, description) VALUES ('billing.manage', 'Trocar o plano');
INSERT INTO role_permissions (role_key, permission_key) VALUES ('owner', 'billing.manage');
```

`database/migrations/20261231000001_subscriptions.down.sql`:

```sql
-- A escolha de plano de cada empresa se perde. Aplicada de novo, todas voltam ao Grátis.
DELETE FROM role_permissions WHERE permission_key = 'billing.manage';
DELETE FROM permissions WHERE key = 'billing.manage';
DROP INDEX proposals_first_sent_idx;
DROP TRIGGER tenants_subscription ON tenants;
DROP FUNCTION start_subscription();
DROP TABLE subscriptions;
DROP FUNCTION current_plan(text, text, date);
DROP TABLE plans;
```

Por que assim:

- **Um gatilho cria a assinatura**, e não o código que cria a empresa. Assim não existe empresa sem plano, nem nos testes, nem se a API antiga voltar.
- **O `INSERT` da API alcança só `tenant_id`.** Uma empresa não consegue nascer num plano maior.
- **`current_plan` tem um lugar só**, como `proposal_state`. Tela, limite e auditoria concordam.
- **`max_members` e `max_customers` são obrigatórios.** Só propostas têm "sem limite".
- **O `NO FORCE` prende `tenants` até o fim da transação.** Por isso a API fica parada durante a migration.

## A conferência de limites

Um lugar só, `modules/billing/limits.rs`:

```rust
/// O que o plano limita.
pub enum Resource { Members, Customers, Proposals }

/// Recusa se não cabe mais um. Prende a assinatura até o fim da transação: a contagem e o que vier
/// depois dela acontecem uma empresa por vez.
pub async fn require_room(tx: &mut TenantTx, resource: Resource) -> Result<(), AppError>;

/// O mesmo, para quem aceita um convite: conta só quem já entrou, e a recusa não mostra números.
pub async fn require_seat(tx: &mut TenantTx) -> Result<(), AppError>;
```

São três consultas, nesta ordem, e **nunca juntas**: travar a assinatura (`FOR NO KEY UPDATE`) e saber o plano; ler os limites dele; contar. Contar na mesma consulta da trava usaria os dados de antes da espera, como já explica `members::authority::lock`.

| Onde | Quando chama | O que conta | O que já está preso |
|---|---|---|---|
| `customers::service::create` | Sempre, antes de gravar. O teto de 10.000 é conferido logo depois da trava, e antes do plano | Clientes não arquivados | Nada |
| `customers::service::set_archived` | Só ao desarquivar, e só se estava arquivado | Os mesmos | O cliente |
| `invitations::service::send` | Sempre, depois de cancelar o convite que este substitui e antes dos limites de envio | Membros e convites em aberto não vencidos | A empresa |
| `invitations::acceptance::join` | Sempre, depois de conferir se o convite vale | Só membros | A empresa |
| `proposals::service::send` | Só na versão 1, depois de conferir os campos | Versões 1 enviadas no mês de `now()` | Orçamento e propostas |

- Com limite `n`, a função recusa quando a contagem já é `n` ou mais. O último cabe, o seguinte não.
- Uma recusa desfaz a transação inteira. O convite que seria substituído continua valendo.
- O horário de envio e o mês contado vêm do mesmo `now()`: um pedido que começou às 23h59 conta no mês que acabava.
- Nenhuma outra função muda. Duplicar um orçamento não passa por aqui: gasta quando for enviado.

## Contrato de erros

| Status | `type` | Quando | O que a pessoa lê |
|---|---|---|---|
| 409 | `plan-limit`, `limit.resource` `members` | Convidar ou reenviar sem vaga | "O plano Grátis vai até 2 pessoas, contando os convites em aberto, e a empresa já tem 2. Um Dono pode mudar de plano." |
| 409 | `plan-limit`, `customers` | Cadastrar ou desarquivar | "O plano Grátis vai até 50 clientes ativos, e a empresa já tem 50. Arquive algum, ou peça a um Dono para mudar de plano." |
| 409 | `plan-limit`, `proposals` | Primeiro envio de um orçamento | "O plano Grátis vai até 10 propostas por mês, e a empresa já enviou 10. A contagem recomeça no dia 1º, ou um Dono pode mudar de plano." |
| 409 | `no-seat` | Aceitar um convite sem vaga | "A empresa está sem vagas. Fale com quem convidou você: este convite continua valendo até vencer." |
| 403 | `forbidden` | Trocar de plano sem ser Dono | A recusa que já existe, também registrada na auditoria |
| 422 | `validation`, campo `plan`: `unknown` | Plano que não existe | "Escolha um plano da lista." |

- `Problem` ganha `limit: { resource, plan, max, used }`, opcional, com o nome do plano. Só `plan-limit` o usa.
- `customer-limit` e `invitation-limit` continuam, para os tetos técnicos. O texto do primeiro passa a dizer "contando os arquivados".
- Acima do limite, o texto continua certo: "vai até 2 pessoas, e a empresa já tem 3".

## Arquivos

| Arquivo | Papel |
|---|---|
| `database/migrations/20261231000001_subscriptions.{up,down}.sql` | Tabelas, assinatura de cada empresa, regras, índice e permissão |
| `apps/api/src/modules/billing/{mod,routes,service,repo,dto}.rs` | Ver e trocar o plano |
| `apps/api/src/modules/billing/limits.rs` | A conferência dos três limites |
| `apps/web/src/lib/features/billing/{PlanUsage,PlanTable,PlanNotice,DemoNotice}.svelte` e `plan.ts` | Uso, comparação, aviso de perto do limite e "nada será cobrado". `plan.ts` tem os textos |
| `apps/web/src/lib/server/api/plan.ts` | Lê o uso para as telas de cadastro, sem derrubá-las se falhar |
| `apps/web/src/routes/(app)/t/[slug=slug]/configuracoes/plano/` | A página |

---

### Task 1: As tabelas e a permissão

**Files:**

- Create: a migration deste plano, `apps/api/tests/api/subscriptions_schema.rs`
- Modify: `apps/api/src/modules/tenants/{role.rs,access.rs}`, `apps/api/.sqlx`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`, `apps/web/src/lib/features/audit/audit.ts` (`ATTEMPT`: "trocar o plano")
- Test: `apps/api/tests/api/{main.rs,common/mod.rs,identity_schema.rs,tenant_isolation.rs}`

**Interfaces:**

- Produces:
  - `Permission::BillingManage` (`billing.manage`), e `ALL` passa a `[Self; 10]`
  - `tenants::access::BillingManage`, que a Tarefa 2 usa
  - Nos testes: `TestDb::tenant_named` cria a empresa no **Equipe**, e `TestDb::set_plan(&tenant, "free")` a põe em outro. Sem isso, os testes que já existem com três pessoas ou mais falhariam por um motivo que não é o deles. Empresas criadas pela própria API continuam nascendo no Grátis

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `toda_empresa_antiga_ganha_o_gratis` | Banco **novo**, `Migrator::run_to(20261230000001)`; duas empresas com pessoas, clientes e propostas acima do Grátis; `run`: uma assinatura para cada, no Grátis, e as contagens das outras tabelas iguais. `FORCE` ligado em `tenants` e `subscriptions`. Apaga o banco no fim |
| `migracao_cega_e_recusada` | O arquivo sem as linhas `NO FORCE`: falha com "não enxerga todas as empresas"; `subscriptions` não existe |
| `migracao_incompleta_e_recusada` | O arquivo deixando uma empresa de fora: falha com "há empresa sem assinatura" |
| `desfazer_e_refazer` | `undo` e `run`: uma assinatura por empresa, e a permissão some e volta |
| `empresa_nova_nasce_no_gratis` | Pela API e direto no banco como `app_user` |
| `os_tres_planos` | Nomes, preços e limites da especificação, por extenso |
| `o_que_a_api_nao_pode` | As recusas da tabela de regras do ensaio, uma a uma |
| `troca_marcada_vale_no_dia` | `current_plan` com amanhã, hoje e ontem, e sem troca |
| `CASES` de `tenant_isolation.rs` | Ganha `subscriptions` |
| `WITHOUT_RLS` de `identity_schema.rs` | Ganha `plans`, e a lista passa a 7. Um teste novo confere que `app_user` só lê `plans` |
| `MATRIX` de `common/mod.rs` | `billing.manage` só em `owner` |

- [x] **Step 2: Ver falhar** `subscriptions_schema::`, com a API de desenvolvimento parada.
- [x] **Step 3: Implementar.** `scripts/api.ps1 migrate` no banco de desenvolvimento **só depois** do Step 1 da Tarefa 6, se ele já tiver dados; na nuvem, num banco descartável. Depois, `scripts/api.ps1 prepare`.
- [x] **Step 4: Ver passar** `cargo test --workspace` inteiro, porque a base dos testes mudou.
- [x] **Step 5: Commit** `feat(api): planos e assinatura no banco`

### Task 2: Ver e trocar o plano

**Files:**

- Create: `apps/api/src/modules/billing/{mod,routes,service,repo,dto}.rs`, `apps/api/tests/api/subscription.rs`
- Modify: `modules/mod.rs`, `openapi.rs`, `shared/audit/action.rs`, `modules/audit/{dto,repo}.rs`, `tests/api/{main.rs,access.rs,audit.rs}` (os mínimos passam a 59 rotas de empresa e 83 `v1`: hoje são 56 e 79), `.sqlx`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`, `apps/web/src/lib/features/audit/{audit.ts,audit.fixture.ts}`
- Test: `apps/web/src/lib/features/audit/audit.spec.ts`, unitários de `action.rs`

**Interfaces:**

- Consumes: `Authorized<Member>`, `Authorized<BillingManage>`, `CurrentSession`, `Money`, `audit::record`.
- Produces:

| Rota | Acesso | Resposta |
|---|---|---|
| `GET /v1/plans` | Sessão | 200 `[Plan]`, do menor para o maior · 401 |
| `GET /v1/t/{slug}/subscription` | Membro | 200 `Subscription` · 404 |
| `PUT /v1/t/{slug}/subscription` `{plan}` | `billing.manage` | 200 `Subscription` · 403 · 404 · 422 |
| `DELETE /v1/t/{slug}/subscription/next` | `billing.manage` | 204, também sem troca marcada · 403 · 404 |

```text
Plan         { key, name, price_monthly, max_members, max_customers,
               max_proposals_month: número | null }
Subscription { plan: Plan, usage: Usage, next: NextPlan | null, next_month: dia }
Usage        { members, customers, proposals }
NextPlan     { plan: chave, name, on: dia }
```

- `next_month` é o próximo dia 1º: quando a contagem recomeça e quando uma descida valeria.
- `GET` usa uma fotografia do banco (`snapshot`). Uma troca que já venceu aparece como o plano atual, com `next` nulo.
- `PUT`, com a assinatura travada, compara `position` com a do plano que vale agora:
  - **maior:** vale na hora e apaga a troca marcada;
  - **menor:** marca para `next_month`, no lugar de outra que houver;
  - **igual:** apaga a troca marcada, se houver. Sem troca, não grava nem registra nada.
- Toda gravação traz junto o plano que vale agora, para uma troca vencida não voltar.
- A lista de planos vem do banco. O corpo aceita texto, e uma chave que não existe dá 422.

**Auditoria**, com `entity` `("tenant", …)`, no assunto Empresa. `TenantAction` passa de 40 a 43:

| Ação | O que guarda | Frase |
|---|---|---|
| `subscription.changed` | `plan: {from, to}` | Ana trocou o plano da empresa de Grátis para Profissional. |
| `subscription.change_scheduled` | `plan: {from, to}`, `on` | Ana marcou a troca do plano da empresa de Equipe para Grátis, a partir de 01/02/2027. |
| `subscription.change_canceled` | `plan: {from, to}` | Ana desistiu da troca do plano da empresa de Equipe para Grátis. |

`AuditDetails` ganha `plan_change: { from, to } | null`, com os **nomes** atuais, lidos de `plans`, e `starts_on: dia | null`. Uma chave que não existe mais deixa `plan_change` nulo, e a frase vira "Ana trocou o plano da empresa."

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `todo_membro_ve_so_o_dono_troca` | As quatro funções leem. Administrador, Vendas e Leitura: 403 no `PUT` e no `DELETE`, com a recusa registrada. Outra empresa: 404 |
| `subir_vale_na_hora` | Do Grátis ao Profissional: resposta, leitura seguinte e auditoria |
| `descer_vale_no_dia_1` | Do Equipe ao Grátis: o plano não muda, `next` traz o próximo dia 1º. Com a data mudada no banco para hoje, vale o Grátis, e `next` fica nulo |
| `descer_nao_apaga_nada` | Empresa com 3 pessoas, 60 clientes e 12 propostas desce, e a data vence: as contagens não mudam, e as três listas continuam completas |
| `desistir_e_trocar_de_ideia` | `DELETE`, `PUT` com o plano atual e uma segunda descida. Sem troca marcada, `DELETE` dá 204 e não registra nada |
| `subir_apaga_a_troca_marcada` | Também depois de a troca ter vencido: a comparação usa o plano que vale agora |
| `dois_donos_trocam_juntos` | Os dois respondem 200, e o que está gravado é o do último, com dois registros coerentes |
| `plano_desconhecido` | 422 no campo `plan`; corpo sem o campo, o erro de hoje |
| `uso_conta_certo` | Convite vencido, cancelado e aceito fora; arquivado fora; versão 2, rascunho e proposta de outro mês fora; cancelada **dentro**. Nada de outra empresa |
| `sem_auditoria_nada_troca` | Com `break_audit`: 500, e a assinatura como estava |
| `toda_acao_vira_registro` (já existe) | Falha até ganhar o cenário das três ações novas |
| `chaves_como_no_banco`, `todo_assunto_tem_acoes` | 50 chaves; Empresa passa de 5 a 8 |
| `as frases da tabela` (site) | As três frases, com e sem detalhes |

- [x] **Step 2: Ver falhar** `subscription::`. **Step 3: Implementar. Step 4: Ver passar** `subscription::`, `audit::`, `access::` e `action::`; regerar o contrato e os tipos; `pnpm --filter web test:unit`, `check` e `lint`.
- [x] **Step 5: Commit** `feat(api): ver e trocar o plano`

### Task 3: Os limites

**Files:**

- Create: `apps/api/src/modules/billing/limits.rs`, `apps/api/tests/api/plan_limits.rs`
- Modify: `modules/customers/service.rs`, `modules/invitations/{service,acceptance}.rs`, `modules/proposals/service.rs`, `shared/error.rs`, as respostas 409 em `modules/{customers,invitations,proposals}/routes.rs`, o comentário de `MAX_OWNED` em `modules/tenants/service.rs` (5 empresas por pessoa não depende do plano), `.sqlx`, contrato e tipos do site
- Modify (site): `apps/web/src/lib/api/problem.ts`, com os textos do [contrato de erros](#contrato-de-erros)
- Test: `tests/api/{main.rs,common/mod.rs,invitations.rs,seed_demo.rs}`, `apps/web/src/lib/server/api/problem.spec.ts`, `apps/web/tests/accounts/helpers.ts`

**Interfaces:**

- Produces: `billing::limits::{Resource, require_room, require_seat}`, `AppError::PlanLimit(ReachedLimit)`, `AppError::NoSeat` e `Problem.limit`.
- Nos testes da API: `TestDb::race` passa a receber a linha que segura os dois pedidos. Os de membros continuam na da empresa; clientes e propostas param na da assinatura.
- Nos testes de ponta a ponta: `usePlan(page, address, 'team')`, pela API, para os cenários com três pessoas ou mais, em `a11y`, `budgets`, `customers`, `members` e `proposals`.

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `o_ultimo_cabe_o_seguinte_nao` | Cada limite do Grátis e do Profissional, chamando a API: o último é aceito; o seguinte, 409 `plan-limit` com `resource`, `plan`, `max` e `used` certos, e **nada** gravado nem auditado |
| `equipe_nao_limita_propostas` | A 101ª do mês passa |
| `dois_pela_ultima_vaga` | Com `race`: dois cadastros, um cadastro e um desarquivar, dois convites, duas propostas de orçamentos diferentes. Um passa, o outro recebe 409, e o total é o limite |
| `troca_de_plano_no_meio` | Uma transação sobe o plano e segura a linha; o cadastro espera e **passa**, com o limite novo |
| `aceitar_sem_vaga` | Com a conta aberta e criando a conta: 409 `no-seat`, sem nenhum número na resposta; nenhuma conta criada; o convite continua valendo e serve depois que abre vaga |
| `mais_convites_que_vagas` | Plano menor, dois convites, uma vaga: ao mesmo tempo, um entra e o outro recebe `no-seat` |
| `convite_vencido_nao_ocupa` | Convidar outra pessoa passa; reenviar o vencido depois, sem vaga, não |
| `reenviar_no_limite_exato` | Passa. Acima do limite, 409, e o link antigo continua funcionando |
| `versao_nova_nao_gasta` | No limite, a versão 2 é enviada, também depois de cancelar a 1. Cancelar não devolve |
| `o_mes_e_o_de_sao_paulo` | Primeiros envios às 23h59 do último dia e à 0h00 do primeiro caem nos meses certos |
| `acima_do_limite_so_nao_acrescenta` | No Grátis, com 3 pessoas, 60 clientes e 12 propostas: ler, editar, arquivar, excluir, mudar função, remover pessoa, trocar link, cancelar, registrar resposta e responder pelo link passam. Os três acréscimos, não |
| `voltar_ao_limite` | Arquivar até 49 e cadastrar um: passa |
| `desarquivar_o_que_nao_esta` | No limite, desarquivar um cliente ativo continua dando 204 |
| `limite_de_clientes` (já existe) | Passa sem mudar: a empresa dos testes está no Equipe, e o teto técnico vem antes |
| `cinquenta_em_aberto` (já existe) | Monta os 49 convites **vencidos**, para chegar ao teto de 50 sem encher o plano |
| `seed_demo.rs` (já existe) | Continua passando, e ganha uma conferência: a empresa está no Grátis e abaixo dos três limites |
| `problem.spec.ts` | Os quatro textos, no limite e acima dele |

- [x] **Step 2: Ver falhar** `plan_limits::`. **Step 3: Implementar. Step 4: Ver passar** `cargo test --workspace` inteiro, Vitest e `tests/accounts`.
- [x] **Step 5: Commit** `feat(api): limites dos planos`

### Task 4: A página do plano

**Files:**

- Create: `routes/(app)/t/[slug=slug]/configuracoes/plano/{+page.server.ts,+page.svelte}`, `lib/features/billing/{plan.ts,PlanUsage.svelte,PlanTable.svelte,DemoNotice.svelte}`, com os testes ao lado
- Modify: `lib/features/tenants/nav.ts`, conforme a [escolha 2](#escolhas)

**Interfaces:**

- Consumes: `apiFor`, `failLoad`, `notice`, `isConfirmed`, `ConfirmForm`, `formatCurrency`, `formatDay`, `Breadcrumbs`, `PageHeader`, `Table`.
- Produces: `DemoNotice`, que toda tela com preço usa, e `isNear(used, max)`, verdadeiro a partir de 80%.

**A página**

- No topo e junto de cada botão: "Assinatura de demonstração. Nada será cobrado."
- **Uso:** "2 de 2 pessoas, contando os convites em aberto", "31 de 50 clientes ativos", "4 de 10 propostas neste mês. A contagem recomeça em 01/02/2027." O número vem em texto; a barra é só um reforço. Perto do limite, "Perto do limite"; nele, "No limite"; acima, "Acima do limite: nada foi apagado, mas não dá para acrescentar."
- **Comparação:** os três planos numa tabela, com o atual marcado em texto. A 375 px, vira uma lista.
- **Botões**, só para o Dono: "Mudar para o Profissional". Subir envia direto. Descer pergunta antes: a data, e o que passa do limite do plano menor, com os números da empresa. "Em 01/02/2027, a empresa passa ao Grátis. Ela tem 3 pessoas, e o Grátis vai até 2: ninguém sai e nada é apagado, mas não dará para convidar."
- **Troca marcada:** "A empresa passa ao Grátis em 01/02/2027", com "Continuar no Equipe".
- Quem não é Dono vê tudo sem os botões, com "Só um Dono pode mudar de plano."
- A mensagem depois de trocar sai da **resposta da API**, e não do botão apertado: outro Dono pode ter mudado o plano nesse meio-tempo.
- Rodapé: "Os preços são provisórios", e o texto sobre os clientes arquivados, conforme a [escolha 1](#escolhas).

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `load` | Uso e planos; a página abre para as quatro funções; outra empresa, a página que não existe |
| Ações `subir` e `descer` | Descer sem confirmar pergunta na página, sem chamar a API. A mensagem segue a resposta, também quando "subir" virou uma troca marcada |
| Uso | 0, 79%, 80%, 100% e acima; "Sem limite" nas propostas do Equipe; singular e plural |
| Comparação | O plano atual diz isso em texto; botões só com `billing.manage` |
| `todo preço tem o aviso` | Percorre os componentes que usam `price_monthly` e falha se a tela não tiver o texto de demonstração |
| Menu | Conforme a escolha 2, com o item certo marcado como atual |

- [x] **Step 2: Ver falhar. Step 3: Implementar. Step 4: Ver passar** com `pnpm --filter web test:unit`, `check` e `lint`.
- [x] **Step 5: Commit** `feat(web): página do plano`

### Task 5: O aviso onde se cria

**Files:**

- Create: `lib/features/billing/PlanNotice.svelte`, `lib/server/api/plan.ts`, com os testes
- Modify: `clientes/novo`, `clientes/[id=uuid]` (só arquivado), `membros`, `orcamentos/novo` (que cadastra cliente na mesma tela) e `propostas/[id=uuid]` (só rascunho da versão 1), em `routes/(app)/t/[slug=slug]/`

**O aviso**

- A partir de 80%, uma linha acima do formulário: "Restam 4 clientes no plano Grátis." No limite: "A empresa está no limite de 50 clientes ativos do plano Grátis." Com o link "Ver plano e uso".
- Não abre janela, não tira o botão e não impede de tentar: entre abrir a tela e enviar, uma vaga pode surgir.
- Só para quem pode criar aquilo. Quem só lê não o vê.

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `PlanNotice` | Nada abaixo de 80%; os textos a partir daí, no singular e no plural; nada quando não há limite |
| `load` das cinco telas | Pede o uso só para quem pode criar; com a API falhando nessa consulta, a página abre sem o aviso |
| Recusa em cada tela | O texto aparece, e **o que foi digitado continua no formulário** |
| Cadastro rápido de cliente em `orcamentos/novo` | O mesmo, pelo caminho do navegador (`lib/api/browser.ts`) |
| `/convite` | `no-seat` com a conta aberta e ao criar a conta: o nome continua, a senha não volta |

- [x] **Step 2: Ver falhar. Step 3: Implementar. Step 4: Ver passar. Step 5: Commit** `feat(web): aviso perto do limite do plano`

### Task 6: Ponta a ponta, medidas e o banco de desenvolvimento

**Files:**

- Create: `apps/web/tests/accounts/plan.e2e.ts`
- Modify: `apps/web/tests/accounts/a11y.e2e.ts`, `docs/security/security-test-results.md`

- [x] **Step 1, antes de aplicar no banco de desenvolvimento** (feito em 2026-12-31, [como foi](etapa-6-bloco-2-decisoes-e-pendencias.md#conferência-manual))**:**
  1. Parar a API e o site.
  2. Fazer uma cópia do banco com `pg_dump`, restaurá-la num banco de teste e conferir as contagens de todas as tabelas, como no bloco 1.
  3. Anotar as contagens de empresas, membros, convites, clientes, orçamentos e propostas, **como `postgres`**. Com `app_owner`, o isolamento esconde tudo e a contagem dá 0.
  4. `scripts/api.ps1 migrate`.
  5. Contar de novo: iguais. Rodar a [consulta do uso](#a-consulta-do-uso), também como `postgres`, e conferir: toda empresa no Grátis, e quais já passam de um limite.
  6. Diferença ou erro: parar, aplicar o `.down.sql` e avisar. A cópia de segurança fica guardada.
  7. Abrir o site na conta de demonstração, ver o plano e o uso, subir e descer de plano.
- [x] **Step 2: Cenários que falham primeiro**

| Cenário | Verificação |
|---|---|
| "Limite de pessoas" | No Grátis, o Dono convida uma pessoa, que entra. O segundo convite é recusado, com o e-mail ainda no campo. O Dono sobe de plano pela tela, e o convite passa |
| "Limite de clientes e de propostas" | Montados perto do limite pela API; o último e o seguinte pela tela, com o aviso antes |
| "Descer" | Marcar, desistir, marcar de novo; a data vence no banco; nada some, e não dá para acrescentar |
| "Quem não é Dono" | Vendas vê o uso, sem botões |
| "Convite sem vaga" | A pessoa convidada lê o que fazer, e entra depois que abre vaga |
| "Sem JavaScript" | Subir, descer com a pergunta na página, desistir e ser recusado no limite |
| Acessibilidade | Página do plano nas três situações de uso e com a pergunta aberta, e o aviso nas telas de cadastro: dois temas, 375 px e computador, só com o teclado |

- [x] **Step 3: Ver passar** as suítes inteiras: `cargo test --workspace`, Vitest, `tests/accounts` e `tests/e2e`.
- [x] **Step 4: Medir**, num banco descartável com 10 mil clientes e 20 mil orçamentos: cada contagem, a consulta da tela e 20 cadastros simultâneos na mesma empresa, antes e depois da trava. Repetir com `plan_cache_mode = force_generic_plan`. **Se conferir um limite passar de 10 ms, parar e reavaliar.**
- [x] **Step 5: Quebrar de propósito, uma por vez,** e ver um teste falhar: o `NO FORCE`; a conferência da migration; o gatilho; a trava, em cada limite; as duas consultas juntas; `>=` por `>`; o fuso; o filtro da versão 1; o convite vencido; a permissão da rota; o plano que vale agora no `PUT`; o aviso de demonstração.
- [x] **Step 6: Commit** `test: planos e limites de ponta a ponta`

#### A consulta do uso

Só lê. Serve depois da migration, como `postgres`:

```sql
SELECT t.slug, coalesce(p.name, '-') AS plano, u.pessoas, u.clientes, u.propostas,
       concat_ws(', ', CASE WHEN u.pessoas > p.max_members THEN 'pessoas' END,
                 CASE WHEN u.clientes > p.max_customers THEN 'clientes' END,
                 CASE WHEN u.propostas > p.max_proposals_month THEN 'propostas' END) AS acima
FROM tenants t
LEFT JOIN subscriptions s ON s.tenant_id = t.id
LEFT JOIN plans p ON p.key = current_plan(s.plan_key, s.next_plan_key, s.next_plan_on)
CROSS JOIN LATERAL (
  SELECT (SELECT count(*) FROM tenant_memberships m WHERE m.tenant_id = t.id)
         + (SELECT count(*) FROM tenant_invitations i
            WHERE i.tenant_id = t.id AND i.accepted_at IS NULL AND i.revoked_at IS NULL
              AND i.expires_at > now()) AS pessoas,
         (SELECT count(*) FROM customers c
          WHERE c.tenant_id = t.id AND c.archived_at IS NULL) AS clientes,
         (SELECT count(*) FROM proposals r
          WHERE r.tenant_id = t.id AND r.version = 1
            AND r.sent_at >= date_trunc('month', app_today()::timestamp) AT TIME ZONE 'America/Sao_Paulo') AS propostas
) u
ORDER BY t.slug;
```

### Task 7: Documentação, revisão e fechamento

- [x] **Step 1:** Marcar os critérios do bloco 2 na especificação, cada um com o arquivo que o prova.
- [x] **Step 2:** Atualizar `modelo-de-dados.md` (as duas tabelas, a ordem das travas, o índice), `security-architecture.md`, `threat-model.md` (limite burlado pela API ou com pedidos juntos), `security-checklist.md` ("Limites de plano verificados no backend"), `security-test-results.md`, `docs/api/openapi.json` e o README. Na especificação da Etapa 4, seções 4.5 e 14, uma nota: as 5 empresas por pessoa **não** passam a depender do plano. Nenhuma ADR neste bloco.
- [x] **Step 3:** Revisão independente da ramificação inteira, com o [foco da revisão](#foco-da-revisão). Corrigir o que for importante, cada item com um teste que falhava antes.
- [x] **Step 4:** Relatório em português simples: o que foi feito, o que não foi verificado e cada decisão com o custo de mudar.
- [x] **Step 5: Commit** `docs: planos, assinatura simulada e limites`

## Critérios de pronto e onde cada um é provado

| Critério da especificação | Tarefa | Prova |
|---|---|---|
| Cada limite recusado pela API no valor exato | 3 | `o_ultimo_cabe_o_seguinte_nao` |
| Dois pedidos pela última vaga: um só passa, nos três | 3 | `dois_pela_ultima_vaga`, `mais_convites_que_vagas` |
| Versão nova não gasta; o mês é o de São Paulo | 3 | `versao_nova_nao_gasta`, `o_mes_e_o_de_sao_paulo` |
| Descer não apaga nem esconde nada, e só vale no dia 1º | 2, 3, 6 | `descer_vale_no_dia_1`, `descer_nao_apaga_nada`, `acima_do_limite_so_nao_acrescenta`, cenário "Descer" |
| Empresas existentes no Grátis; demonstração funcionando | 1, 3, 6 | `toda_empresa_antiga_ganha_o_gratis`, `seed_demo.rs`, conferência no banco de desenvolvimento |
| Toda tela com preço diz que nada é cobrado | 4 | `todo preço tem o aviso` |
| Conferir um limite em até 10 ms | 6 | Medidas em `security-test-results.md` |

## Fora deste bloco

Cobrança, cartão, nota, período de teste e cupom. O administrador do Moxeva trocar o plano ou suspender uma empresa (bloco 3). Limite de catálogo, de orçamentos ou de empresas por pessoa. E-mail quando a empresa chega perto do limite ou na véspera de uma descida. Página pública de preços. Mudar os planos por uma tela.

## Escolhas

Os planos, os limites, os preços e o que acontece ao passar do limite já foram aprovados em 2026-12-29. As recomendações destas quatro foram **aprovadas em 2026-12-30**. Da mais cara para a mais barata de mudar depois.

**1. Os 10.000 clientes do plano Equipe.** Hoje o Moxeva guarda no máximo 10.000 clientes por empresa, **contando os arquivados**. O plano promete 10.000 **ativos**. Mudar a promessa ou o máximo?
- *Para quem usa:* só importa a uma empresa enorme. Com 9.000 ativos e 1.000 arquivados, ela não cadastra mais nenhum, mesmo no plano maior.
- *Aprovado em 2026-12-30:* deixar o máximo como está e dizer isso na página do plano: "Cada empresa guarda até 10.000 clientes, contando os arquivados." As telas foram medidas com esse tamanho.
- *Mudar depois:* aumentar é médio, porque pede medir as telas de novo. O texto é barato.

**2. Onde fica a página do plano.** Vendas e Leitura não abrem Configurações, e todos precisam poder ver o limite em que esbarram.
- *Para quem usa:* um item "Plano" no menu aparece para todo mundo. Dentro de Configurações, só Dono e Administrador o achariam.
- *Aprovado em 2026-12-30:* um item "Plano" no menu, para todos. Só o Dono vê os botões de troca.
- *Mudar depois:* barato. É um link.

**3. As propostas já enviadas no mês em que isto começar.** Contam para o limite, ou a contagem começa do zero?
- *Para quem usa:* contando, uma empresa que já enviou 10 neste mês só envia para um orçamento novo no dia 1º, ou subindo de plano, de graça.
- *Aprovado em 2026-12-30:* contar. O número da tela é sempre "orçamentos enviados neste mês", sem uma exceção para explicar, e no dia 1º a diferença some sozinha.
- *Mudar depois:* não faz sentido mudar: só vale no primeiro mês.

**4. O plano da conta de demonstração.** Grátis, como as outras, ou Equipe, para nunca esbarrar em limite?
- *Para quem usa:* no Grátis, ela mostra os limites funcionando. Para convidar mais de uma pessoa, é preciso subir de plano, com um clique.
- *Aprovado em 2026-12-30:* Grátis. É o que um cliente novo vai ver.
- *Mudar depois:* barato. É um clique na própria conta.
