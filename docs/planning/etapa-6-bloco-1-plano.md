# Etapa 6, bloco 1 — Auditoria consultável: plano de implementação

> **Situação:** **aprovado em 2026-12-30**, com as [duas recomendações do fim](#escolhas). A programação começou em 2026-12-30, a partir da `main` em `28b0564`, já com o bloco 4 da Etapa 5, e o resultado foi aprovado no mesmo dia. A migration e as consultas foram ensaiadas num banco temporário, já apagado ([resultados](#ensaio-no-banco)).
>
**Só quer ver o que foi escolhido?** Vá direto às [escolhas](#escolhas).

**Objetivo:** o Dono e o Administrador veem, em português, o que cada pessoa fez na empresa, e o histórico dos orçamentos deixa de depender da auditoria, que vai ganhar prazo no bloco 4.

**Arquitetura:** uma migration cria `budget_events`, copia para ela o histórico que hoje está em `audit_logs` e confere a cópia antes de confirmar. Um módulo só de leitura, `audit`, responde à tela. As ações viram uma lista fechada no Rust, que passa pelo contrato e chega ao site: uma ação sem frase não compila. A tela é um formulário GET com links, e funciona sem JavaScript.

**Stack:** a da Etapa 5. **Nenhuma biblioteca nova.**

**Especificação:** [etapa-6-administracao-e-assinaturas.md](../specs/etapa-6-administracao-e-assinaturas.md), seções 3, 4 (item 8), 5.3, 6 (`audit.read`), 7.1 (`budget_events`), 8, 9, 11, 12 (**bloco 1**) e 13, e a decisão 9.

**Depende de:** bloco 4 da Etapa 5 terminado e na ramificação de onde este sair. Os nomes de arquivos, tabelas e funções foram conferidos em `5228ff2` e de novo em `28b0564`. A única diferença: a conta de demonstração saiu de `cli.rs` para `demo.rs`. A numeração da migration continua livre.

## Restrições globais

- Valem as dos planos da Etapa 5, blocos [1](etapa-5-bloco-1-plano.md#restrições-globais), [2](etapa-5-bloco-2-plano.md#restrições-globais), [3](etapa-5-bloco-3-plano.md#restrições-globais) e [4](etapa-5-bloco-4-plano.md#restrições-globais): SQL só por macros em `src/`, sem `unwrap` fora de testes, textos em português, só tokens de estilo do projeto, nunca `tenant_id` nem `user_id` em corpo, resposta ou endereço.
- **O histórico de cada orçamento fica idêntico:** mesmos eventos, na mesma ordem, com a mesma hora, a mesma pessoa e o mesmo conteúdo. Qualquer diferença desfaz a migration.
- **A API fica parada enquanto a migration roda.** A versão antiga só grava na auditoria: o que ela gravasse depois da cópia não apareceria no histórico.
- `ip_hash`, `user_agent` e `request_id` **não são lidos** por nenhuma consulta do módulo novo. Não basta deixá-los fora da resposta.
- A tela mostra no máximo o **último ano** (decisão 9). O limite está na consulta, e não só na tela. Nada é apagado neste bloco.
- Os dias dos filtros são os de São Paulo, e quem os converte é o banco.
- Consultas da tela em até **50 ms** no banco, com 500 mil registros de uma empresa, com e sem filtros.
- A auditoria continua sem dados de clientes: nenhum formato gravado muda neste bloco.
- WCAG 2.2 AA nos dois temas, a partir de 375 px. **Tudo neste bloco funciona sem JavaScript.**
- Uma suíte pesada por vez. Um commit por tarefa, numa ramificação própria, que só entra na `main` depois da conferência.

## Foco da revisão

Seis situações que machucam quem usa e que um teste comum deixaria passar:

1. **A migration termina sem erro e copia zero eventos.** Foi o que aconteceu no ensaio com a cópia escrita do jeito óbvio: as tabelas escondem as linhas até de quem é dona delas. Todo orçamento apareceria sem histórico. Tarefa 1.
2. **Excluir um orçamento para de funcionar**, porque a tabela nova recusa apagar eventos e o orçamento leva os dele junto. Tarefa 1.
3. **Uma mudança entra no histórico e não na auditoria, ou o contrário.** As duas gravações são da mesma transação. Tarefa 1.
4. **Alguém filtra por "Equipe" e a tela demora**, porque quase tudo na empresa é orçamento e o banco percorre o ano inteiro para achar 25 linhas. Tarefa 3.
5. **O identificador de uma pessoa de outra empresa no endereço** revela se ela existe ou o que fez. Tarefa 3.
6. **Alguém procura uma aprovação feita pelo cliente e conclui que ela não existe.** Respostas pelo link nunca entraram na auditoria: ficam no histórico da proposta. A tela precisa dizer isso. Tarefa 4.

## Diferenças em relação à especificação

**Não funcionaria como está escrito**

- **"A migration copia os eventos que já existem" não acontece com um `INSERT … SELECT` comum.** A migration roda como `app_owner`, que também obedece ao isolamento entre empresas (`FORCE ROW LEVEL SECURITY`) e não abre o contexto de nenhuma. Ela suspende o `FORCE` em `audit_logs` e `budgets` só durante a própria transação e confere o resultado. Se errado: histórico vazio, sem nenhum erro. É o motivo da [conferência em quatro lugares](#como-se-prova-que-o-histórico-não-mudou).
- **"Só inserção" e "some com o orçamento" brigam entre si.** O gatilho `forbid_change()`, usado em `proposal_events`, recusaria a exclusão em cascata. Na tabela nova, ele só recusa o `DELETE` direto. Se errado: não se exclui mais nenhum orçamento, e o ensaio e um teste mostram.
- **Páginas numeradas não cabem na meta.** Com 500 mil registros, contar o total levou de 77 a 84 ms e abrir a última página, mais de 100 ms, mesmo com o índice certo. A tela tem "Mais antigas" e "Voltar às mais recentes", e a rota recebe `before` no lugar de `page`. Com isso, toda consulta ficou abaixo de 1,5 ms. [Aprovado](#escolhas). Se errado: a tela ganha números, e a meta sobe.
- **O filtro `actor` não pode ser o identificador da pessoa**, que por regra nunca sai numa resposta, e o do vínculo some quando ela deixa a empresa. `actor` é o identificador de **um registro feito por ela**, e o banco acha a pessoa a partir dele, dentro da empresa. Se errado: um campo do contrato.

**Decisões que a especificação deixa em aberto**

- **As quatro ações do histórico são gravadas nos dois lugares**, `budget_events` e `audit_logs`, na mesma transação. A auditoria continua completa, e desfazer a migration não perde nada. Se errado: uma linha a mais por mudança.
- **Eventos de orçamentos já excluídos não são copiados.** A página deles responde 404 hoje e continuará respondendo. Seguem na auditoria. Se errado: não há como copiá-los, porque a tabela exige o orçamento.
- **Respostas do cliente pelo link não entram na auditoria**, como hoje. Um texto na tela explica onde estão. Se errado: um evento a mais em `proposals/service.rs`, que só valeria dali em diante.
- **O período e o ano contam da meia-noite de São Paulo**, menos no limite de 1 ano, que é o instante exato. Se errado: uma expressão.
- **O filtro por pessoa inclui quem saiu da empresa**, marcado com "(saiu)". Contas que não existem mais não têm nome e ficam fora do filtro; as linhas delas continuam na lista, como "Alguém que saiu". Se errado: uma consulta.
- **A frase traz o nome atual do registro**, lido do cadastro na hora. [Aprovado](#escolhas).
- **Uma ação que o código não conhece aparece como "Outra ação" na lista geral, mas não quando há filtro**, porque não se sabe a que assunto pertence. Isso só ocorre se a API voltar a uma versão anterior. Se errado: um índice a mais.
- **Consultar a auditoria não é auditado**, como toda leitura hoje. Se errado: uma ação a mais.

---

## Ensaio no banco

Feito em 2026-12-29 e 30, num PostgreSQL 18.7 temporário, já apagado, com todas as migrations de `etapa-5-bloco-4`. Os dados foram inventados: **o banco de desenvolvimento não foi tocado nem lido**.

**A cópia**

| Ensaiado | Resultado |
|---|---|
| Cópia escrita do jeito óbvio, como `app_owner` | **0 linhas copiadas, nenhum erro** |
| A mesma, com a conferência | Recusada: "a cópia do histórico não enxerga todas as empresas" |
| A deste plano: 2 empresas, 1.138 eventos, com horas repetidas, contas inexistentes e orçamentos excluídos | Idêntica, linha por linha, na mesma ordem |
| A deste plano: 326.131 eventos em 18.563 orçamentos | A mesma [impressão digital](#como-se-prova-que-o-histórico-não-mudou) antes e depois. 6 s no total, com os índices |
| Cópia estragada de propósito: sem o `copied_from`; hora mudada em 1 microssegundo; eventos sem conteúdo deixados de fora | As três recusadas, e tudo desfeito, com o `FORCE` ligado |
| Desfazer (`.down.sql`) e refazer | A mesma impressão digital nas três vezes |

**As regras da tabela**

| Ensaiado | Resultado |
|---|---|
| `app_user` sem contexto; com o de uma empresa | Nada; só os eventos dela |
| `app_user`: alterar, apagar, gravar sem autor, gravar em outra empresa, gravar para orçamento inexistente | Tudo recusado |
| `app_user` exclui um orçamento com 32 eventos | Os 32 somem, os outros 537 ficam |
| `app_owner` e `postgres`: `DELETE` direto. `app_owner`: `UPDATE` e `TRUNCATE` | Recusados |
| `app_owner` exclui uma empresa inteira, sem propostas | Os eventos vão junto |

**Tempo da tela**, com 501 mil registros de uma empresa, 20 pessoas, 10 mil clientes e 19 mil orçamentos:

| Consulta | Índices de hoje | Deste plano |
|---|---:|---:|
| Primeira página, sem filtro | 0,5 ms | 0,05 ms |
| Página antiga, sem filtro | 384 a 406 ms, por número | 0,08 ms |
| Assunto raro ("Equipe") | 191 a 195 ms | 0,07 ms |
| Um dia, há 200 dias, com todas as ações | Não medido | 0,25 ms |
| Pessoa com poucos registros; pessoa comum, página antiga | 0,6 a 0,9 ms; não medido | 0,16 ms; 0,15 ms |
| Completar as 26 linhas com nomes e números | — | 0,9 a 1 ms |
| Lista de pessoas do filtro | 92 a 93 ms | 0,5 ms |

Três cuidados apareceram no ensaio e estão nas consultas deste plano:

- Com o índice de hoje, o banco podia trocar de estratégia depois de alguns pedidos iguais e levar 227 ms na primeira página. O índice que inclui o `id` resolveu, nas duas estratégias.
- Dois limites de data final na mesma consulta levaram a 18 ms, porque o banco começava pelo mais novo. Agora há um só limite superior.
- Pedir "qualquer destas ações" de uma vez percorre o ano. A consulta pede 26 de cada ação e junta.

**Não ensaiado:** o tempo de gravação com um índice a mais; a exclusão de uma empresa com propostas enviadas, que é do bloco 4; o banco de desenvolvimento (Tarefa 5).

## A migration

`database/migrations/20261230000001_audit.up.sql`, ensaiada como está. Se a data mudar, o nome precisa continuar depois de `20261227000001_logos`.

```sql
-- Histórico do orçamento em tabela própria e acesso à auditoria (especificação da Etapa 6,
-- seções 5.3, 6 e 7).

-- Dura tanto quanto o orçamento; a auditoria terá prazo. Sem IP nem navegador.
CREATE TABLE budget_events (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL,
  budget_id uuid NOT NULL,
  type text NOT NULL CHECK (type IN ('created', 'updated', 'archived', 'restored')),
  -- Sem chave para pessoas: excluir uma conta não pode mudar uma linha que só aceita inserção.
  actor_user_id uuid,
  changes jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  -- Sem chave direta para tenants: apagar a empresa apaga os orçamentos, e eles levam os eventos.
  FOREIGN KEY (tenant_id, budget_id) REFERENCES budgets (tenant_id, id) ON DELETE CASCADE
);

-- Com FORCE, nem a dona das tabelas lê auditoria e orçamentos: a cópia terminaria sem erro e
-- vazia. Vale só até o fim desta transação, que também impede qualquer gravação nas duas.
ALTER TABLE audit_logs NO FORCE ROW LEVEL SECURITY;
ALTER TABLE budgets NO FORCE ROW LEVEL SECURITY;

INSERT INTO budget_events (id, tenant_id, budget_id, type, actor_user_id, changes, created_at)
SELECT a.id, a.tenant_id, a.entity_id, substr(a.action, 8), a.actor_user_id, a.changes, a.created_at
FROM audit_logs a
JOIN budgets b ON b.tenant_id = a.tenant_id AND b.id = a.entity_id
WHERE a.entity_type = 'budget'
  AND a.action IN ('budget.created', 'budget.updated', 'budget.archived', 'budget.restored');

-- Confere antes de confirmar. Qualquer diferença desfaz a migration inteira.
DO $$
DECLARE
  different bigint;
BEGIN
  IF row_security_active('audit_logs') OR row_security_active('budgets')
     OR row_security_active('budget_events') THEN
    RAISE EXCEPTION 'a cópia do histórico não enxerga todas as empresas';
  END IF;
  WITH before AS (
    SELECT a.id, a.tenant_id, a.entity_id, a.action, a.actor_user_id, a.changes, a.created_at
    FROM audit_logs a
    WHERE a.entity_type = 'budget'
      AND a.action IN ('budget.created', 'budget.updated', 'budget.archived', 'budget.restored')
      AND EXISTS (SELECT 1 FROM budgets b WHERE b.tenant_id = a.tenant_id AND b.id = a.entity_id)
  ), after AS (
    SELECT id, tenant_id, budget_id, 'budget.' || type, actor_user_id, changes, created_at
    FROM budget_events
  )
  SELECT count(*) INTO different FROM (
    (TABLE before EXCEPT ALL TABLE after) UNION ALL (TABLE after EXCEPT ALL TABLE before)
  ) d;
  IF different <> 0 THEN
    RAISE EXCEPTION 'o histórico copiado difere do original em % eventos', different;
  END IF;
END;
$$;

ALTER TABLE audit_logs FORCE ROW LEVEL SECURITY;
ALTER TABLE budgets FORCE ROW LEVEL SECURITY;

CREATE INDEX budget_events_budget_idx
  ON budget_events (tenant_id, budget_id, created_at DESC, id DESC);

CREATE TRIGGER budget_events_append_only BEFORE UPDATE OR TRUNCATE ON budget_events
  FOR EACH STATEMENT EXECUTE FUNCTION forbid_change();
-- Um evento só sai junto com o orçamento dele: um DELETE direto roda fora de qualquer gatilho, e a
-- cascata, dentro de um.
CREATE TRIGGER budget_events_only_cascade BEFORE DELETE ON budget_events
  FOR EACH STATEMENT WHEN (pg_trigger_depth() = 0) EXECUTE FUNCTION forbid_change();

ALTER TABLE budget_events ENABLE ROW LEVEL SECURITY;
ALTER TABLE budget_events FORCE ROW LEVEL SECURITY;
CREATE POLICY budget_events_read ON budget_events FOR SELECT TO app_user
  USING (tenant_id = (SELECT app_current_tenant()));
-- A empresa sempre assina o que faz.
CREATE POLICY budget_events_insert ON budget_events FOR INSERT TO app_user
  WITH CHECK (tenant_id = (SELECT app_current_tenant()) AND actor_user_id IS NOT NULL);
GRANT SELECT, INSERT ON budget_events TO app_user;

-- A tela mostra 26 linhas a partir de um ponto, com ou sem assunto e pessoa. Cada índice entrega
-- uma dessas perguntas já em ordem.
CREATE INDEX audit_logs_recent_idx ON audit_logs (tenant_id, created_at DESC, id DESC);
CREATE INDEX audit_logs_action_idx ON audit_logs (tenant_id, action, created_at DESC, id DESC);
CREATE INDEX audit_logs_person_idx
  ON audit_logs (tenant_id, actor_user_id, action, created_at DESC, id DESC);
-- O primeiro é o começo de audit_logs_recent_idx; o segundo só servia ao histórico do orçamento.
DROP INDEX audit_logs_tenant_idx, audit_logs_entity_idx;

INSERT INTO permissions (key, description) VALUES ('audit.read', 'Consultar a auditoria');
INSERT INTO role_permissions (role_key, permission_key) VALUES
  ('owner', 'audit.read'), ('admin', 'audit.read');
```

`database/migrations/20261230000001_audit.down.sql`:

```sql
-- Nada se perde: cada evento do histórico continua também na auditoria.
DELETE FROM role_permissions WHERE permission_key = 'audit.read';
DELETE FROM permissions WHERE key = 'audit.read';
CREATE INDEX audit_logs_tenant_idx ON audit_logs (tenant_id, created_at DESC);
CREATE INDEX audit_logs_entity_idx ON audit_logs (tenant_id, entity_type, entity_id, created_at DESC);
DROP INDEX audit_logs_recent_idx, audit_logs_action_idx, audit_logs_person_idx;
DROP TABLE budget_events;
```

Por que assim:

- **Mesmo `id`, mesma hora.** A ordem do histórico é `created_at DESC, id DESC`. Copiar o `id` mantém a ordem de dois eventos do mesmo instante.
- **`changes` inteiro**, sem interpretar. Se um evento antigo tiver um formato esperado só pela leitura, ele continua igual.
- **A cópia vem antes** de ligar as regras de `budget_events`, que senão valeriam para ela.
- **A conferência usa `EXCEPT ALL` nos dois sentidos:** acusa evento a mais, a menos, repetido ou diferente em qualquer coluna.
- **O SQLx roda cada migration numa transação.** Uma falha desfaz a tabela, a cópia e o `NO FORCE`.

## Como se prova que o histórico não mudou

| Quando | O quê | Onde |
|---|---|---|
| Ao aplicar, em qualquer banco | A conferência dentro da migration. Diferença: nada é aplicado | Migration |
| A cada execução dos testes | Banco novo, preenchido na versão anterior, migrado e comparado, linha por linha | `a_migration_copia_o_historico_igual` |
| A cada execução dos testes | A consulta antiga e a nova dão o mesmo sobre o que a API grava | `historico_igual_ao_da_auditoria` |
| Uma vez, no banco de desenvolvimento | Impressão digital antes e depois | Tarefa 5 |

**Impressão digital.** É um código curto que muda se qualquer evento mudar, até na ordem ou no nome de quem fez. Rodar **como `postgres`**: com `app_owner`, o isolamento esconde tudo e a contagem dá 0.

Antes da migration:

```sql
SELECT count(*) AS eventos, count(DISTINCT budget_id) AS orcamentos,
       md5(string_agg(md5(l::text), '' ORDER BY tenant_id, budget_id, posicao)) AS impressao
FROM (
  SELECT a.tenant_id, a.entity_id AS budget_id,
         row_number() OVER (PARTITION BY a.tenant_id, a.entity_id
                            ORDER BY a.created_at DESC, a.id DESC) AS posicao,
         substr(a.action, 8) AS tipo, u.name AS quem, a.changes, extract(epoch FROM a.created_at) AS quando
  FROM audit_logs a
  JOIN budgets b ON b.tenant_id = a.tenant_id AND b.id = a.entity_id
  LEFT JOIN users u ON u.id = a.actor_user_id
  WHERE a.entity_type = 'budget'
    AND a.action IN ('budget.created', 'budget.updated', 'budget.archived', 'budget.restored')
) l;
```

Depois:

```sql
SELECT count(*) AS eventos, count(DISTINCT budget_id) AS orcamentos,
       md5(string_agg(md5(l::text), '' ORDER BY tenant_id, budget_id, posicao)) AS impressao
FROM (
  SELECT e.tenant_id, e.budget_id,
         row_number() OVER (PARTITION BY e.tenant_id, e.budget_id
                            ORDER BY e.created_at DESC, e.id DESC) AS posicao,
         e.type AS tipo, u.name AS quem, e.changes, extract(epoch FROM e.created_at) AS quando
  FROM budget_events e
  LEFT JOIN users u ON u.id = e.actor_user_id
) l;
```

As três colunas precisam ser iguais. Se não forem: parar, não abrir a API e aplicar o `.down.sql`, que volta à leitura antiga sem perder nada.

## Contrato de erros

Nenhum tipo novo.

| Status | `type` | Quando | O que a pessoa lê |
|---|---|---|---|
| 403 | `forbidden` | Vendas ou Leitura | A página de acesso negado que já existe |
| 404 | `not-found` | Empresa inexistente ou de outra pessoa | A página "Página não encontrada" que já existe |
| 422 | `validation`, campo `from` ou `to`: `invalid_date` | Data que não existe | "Informe uma data que exista." |
| 422 | `validation`, campo `to`: `before_start` | Fim antes do começo | "O fim precisa ser depois do começo, ou no mesmo dia." |
| 422 | `validation`, campo `subject`: `invalid` | Assunto fora da lista | Nada: o site troca o endereço |
| 422 | `validation`, campo `actor` ou `before`: `unknown` | Registro inexistente **ou de outra empresa**, com a mesma resposta | Nada: o site troca o endereço |

"Trocar o endereço" é um redirecionamento 303 para a mesma tela sem o filtro que não vale. Acontece com um endereço antigo guardado, depois de o bloco 4 apagar registros.

## Arquivos

| Arquivo | Papel |
|---|---|
| `database/migrations/20261230000001_audit.{up,down}.sql` | Tabela, cópia, conferência, índices e permissão |
| `apps/api/src/shared/audit/action.rs` | A lista fechada de ações |
| `apps/api/src/modules/audit/{mod,routes,service,repo,dto}.rs` | Consulta da tela, só leitura |
| `apps/web/src/lib/features/audit/audit.ts` | A frase de cada ação |
| `apps/web/src/lib/features/audit/audit-query.ts` | Filtros no endereço |
| `apps/web/src/lib/features/audit/{AuditFilters,AuditList}.svelte` | Filtros e lista |
| `apps/web/src/routes/(app)/t/[slug=slug]/configuracoes/auditoria/` | A página |

---

### Task 1: O histórico em tabela própria

Migration e código vão no **mesmo commit**: com um sem o outro, o que se gravasse no meio ficaria fora do histórico.

**Files:**

- Create: a migration deste plano
- Modify: `apps/api/src/modules/budgets/{repo.rs,service.rs,dto.rs}`, `modules/tenants/{role.rs,access.rs}`, `apps/api/.sqlx`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`
- Create (teste): `apps/api/tests/api/budget_events.rs`
- Test: `apps/api/tests/api/{main.rs,common/mod.rs,budget_history.rs,tenant_isolation.rs}`

**Interfaces:**

- Produces:
  - `Permission::AuditRead` (`audit.read`), e `ALL` passa a `[Self; 9]`
  - `tenants::access::AuditRead`, que a Tarefa 3 usa
  - `HistoryAction::kind(self) -> &'static str` (`created`, `updated`, `archived`, `restored`), ao lado de `event()`
  - `budgets::repo::add_event(tx: &mut TenantTx, id: Uuid, action: HistoryAction, changes: Option<&Value>) -> Result<(), AppError>`. A pessoa vem de `tx.user_id()`, e não de um parâmetro
- Muda por dentro, com a mesma assinatura: `repo::count_events` e `repo::history` leem `budget_events`, sem filtrar ações. Sai `repo::events()`.
- **Não muda:** `GET /v1/t/{slug}/budgets/{id}/history`, `HistoryEvent`, `describeEvent` nem `BudgetHistory.svelte`. No contrato, a única diferença é a permissão nova.

No `service.rs`, uma função nova, `record_history`, grava o evento e depois chama `record`, na mesma transação. `insert`, `update` e `set_archived` usam essa; `delete` e `export` continuam com `record`.

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `a_migration_copia_o_historico_igual` | Banco **novo**, `Migrator::run_to(20261227000001)`; duas empresas com as quatro ações, horas repetidas, autor inexistente, `copied_from`, total mudado, exportação e um orçamento excluído; lê o histórico de cada orçamento com a consulta antiga; `run`; lê com a nova: listas iguais, na mesma ordem. `FORCE` ligado nas três tabelas. Apaga o banco no fim |
| `copia_errada_desfaz_tudo` | O mesmo banco e o arquivo da migration com `a.changes` trocado por `NULL` na cópia: falha com "difere do original"; `budget_events` não existe e o `FORCE` continua ligado |
| `copia_cega_e_recusada` | O arquivo sem as linhas `NO FORCE`: falha com "não enxerga todas as empresas" |
| `desfazer_devolve_a_leitura_antiga` | `undo` até a versão anterior: a consulta antiga dá o mesmo de antes, e os índices de antes existem |
| `historico_igual_ao_da_auditoria` | Pela API: criar, duplicar, editar com e sem mudar o total, arquivar e desarquivar. A consulta antiga, escrita no teste, dá o mesmo que `budget_events` |
| `historico_nao_depende_da_auditoria` | Na mesma transação, com `audit_logs` inacessível, `count_events` e `history` respondem |
| `historico_e_auditoria_andam_juntos` | Com a auditoria quebrada (`break_audit`): 500, orçamento e `budget_events` como estavam. Com `INSERT` em `budget_events` recusado: 500, e nada na auditoria |
| `so_quatro_acoes_entram_no_historico` | Excluir e exportar continuam na auditoria e não gravam evento |
| `excluir_orcamento_leva_o_historico` | Pela API: 204, zero eventos dele, e os de outro intactos |
| `evento_nao_muda_nem_sai_sozinho` | `app_user`: `UPDATE` e `DELETE` recusados por falta de privilégio. `app_owner`: `UPDATE`, `DELETE` e `TRUNCATE` recusados pelo gatilho |
| `evento_tem_autor` | Inserir sem `actor_user_id`: recusado pela policy |
| `CASES` de `tenant_isolation.rs` | Ganha `budget_events`: ler, inserir, alterar e apagar em outra empresa. Sem o caso, `toda_tabela_de_empresa_tem_caso_de_isolamento` já falha |
| `MATRIX` de `common/mod.rs` | `audit.read` em `owner` e `admin` |
| `budget_history.rs` (já existe) | Passa **sem mudar nenhuma expectativa**. Só o comentário do topo, "lido da auditoria", muda |

O teste da migration não usa `app_test`: ele já está migrado e tem uma policy a mais (`audit_test_reader`), que mostra a auditoria à dona e esconderia parte do problema. `Desk::budget_events()`, em `budgets.rs`, lê a **auditoria**: passa a se chamar `audited_budgets()`, para ninguém confundir.

- [x] **Step 2: Ver falhar** `budget_events::`, com a API de desenvolvimento parada.
- [x] **Step 3: Implementar.** `scripts/api.ps1 migrate` no banco de desenvolvimento **só depois** do Step 1 da Tarefa 5, se ele já tiver dados; na nuvem, num banco descartável. Depois, `scripts/api.ps1 prepare`.
- [x] **Step 4: Ver passar** `budget_events::`, `budget_history::`, `budget_changes::`, `tenant_isolation::`, `identity_schema::`, `budgets_schema::` e `access::`.
- [x] **Step 5: Commit** `feat(api): histórico do orçamento em tabela própria`

### Task 2: A lista fechada de ações

Hoje a ação é um texto livre (`&'static str`). Uma ação nova entraria no banco sem ninguém escrever a frase dela.

**Files:**

- Create: `apps/api/src/shared/audit/action.rs`
- Modify: `apps/api/src/shared/audit.rs`; quem grava: `demo.rs`, `modules/auth/service.rs`, `budgets/service.rs`, `catalog/service.rs`, `customers/{service,contacts}.rs`, `invitations/{acceptance,service}.rs`, `members/service.rs`, `proposals/service.rs`, `tenants/{access,logo,profile,routes,service}.rs`, `users/routes.rs`
- Test: unitários em `action.rs`

**Interfaces:**

- Produces:
  - `AuditAction { Account(AccountAction), Tenant(TenantAction) }`, com `key()` e `From` dos dois
  - `AccountAction`: as 7 ações `auth.*`, que nunca têm empresa
  - `TenantAction`: as 40 ações de empresa da [tabela de frases](#as-frases), com `ALL`, `key() -> &'static str`, `parse(&str) -> Option<Self>` e `subject() -> Subject`. `Serialize` e `ToSchema` usam a mesma chave
  - `Subject { Company, Team, Customers, Catalog, Budgets, Proposals }`, em minúsculas no contrato, com `actions() -> Vec<String>`
  - `AuditEvent.action: AuditAction`

As duas listas saem de **uma macro interna**, com uma linha por ação (nome, chave e, nas de empresa, assunto). Assim `ALL`, `key` e `parse` não podem discordar. **Nenhuma chave gravada no banco muda.**

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `chaves_sem_repeticao` | 7 e 40 chaves, todas diferentes, e `parse(key())` devolve a mesma ação |
| `chaves_como_no_banco` | A lista das 47 chaves escrita por extenso: mudar uma por engano falha |
| `todo_assunto_tem_acoes` | Os seis assuntos somam as 40, sem repetir |
| `so_um_lugar_grava_a_auditoria` | Percorre `src/` e acha `INSERT INTO audit_logs` só em `shared/audit.rs` |
| Os que já conferem ações | Passam sem mudar: os textos gravados são os mesmos |

- [x] **Step 2: Ver falhar** `action::`. **Step 3: Implementar.** **Step 4: Ver passar** `cargo test --workspace` inteiro, porque muda quem grava em todos os módulos.
- [x] **Step 5: Commit** `refactor(api): lista fechada de ações da auditoria`

### Task 3: A consulta na API

**Files:**

- Create: `apps/api/src/modules/audit/{mod,routes,service,repo,dto}.rs`, `apps/api/tests/api/audit.rs`
- Modify: `modules/mod.rs`, `openapi.rs` (rota, etiqueta e tipos), `tests/api/{main.rs,access.rs}` (os mínimos de rotas passam a 56 de empresa e 79 `v1`: em `5228ff2` são 55 e 78), `.sqlx`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`

**Interfaces:**

- Consumes: `Authorized<AuditRead>`, `Authorized::snapshot`, `TenantAction`, `Subject`, `shared::date`, `PAGE_SIZE`.
- Produces: `GET /v1/t/{slug}/audit`

| Rota | Acesso | Resposta |
|---|---|---|
| `GET /v1/t/{slug}/audit?actor&subject&from&to&before` | `audit.read` | 200 `AuditPage` · 403 · 404 · 422 |

| Parâmetro | O que é |
|---|---|
| `actor` | Identificador de um registro feito pela pessoa |
| `subject` | `company`, `team`, `customers`, `catalog`, `budgets` ou `proposals` |
| `from`, `to` | Dias, em `AAAA-MM-DD`, os dois inclusive |
| `before` | Identificador do último registro já visto. Traz os mais antigos que ele |

```text
AuditPage   { items: [AuditEntry], next: uuid | null, people: [AuditPerson] }
AuditPerson { id: uuid, name, former: bool }
AuditEntry  { id, at, by: texto | null, action: TenantAction | null,
              target: AuditTarget | null, details: AuditDetails }
AuditTarget { kind: customer | catalog_item | budget | proposal | person,
              id: uuid | null, name, number, version }
AuditDetails{ fields: [AuditField], number, version, copied_from, replaced, role, permission, decision,
              amount, invitations_revoked,
              role_change, name_change, total_change, price_change: { from, to } | null }
```

- `replaced` é a versão que um envio substituiu. Faltava aqui, e a frase aprovada "no lugar da versão anterior" precisa dela.
- `next` é o `before` da página seguinte. A API lê 26 registros e mostra 25: não conta o total.
- `target.id` só vem se o registro ainda existe, e nunca numa pessoa. Excluído: `id` e `name` nulos.
- `details` é montado campo a campo. O `changes` do banco **nunca é repassado**: uma chave que o código não conhece fica de fora, e um formato inesperado vira nulo, sem derrubar a página.
- `AuditField` é outra lista fechada: `name`, `legal_name`, `kind`, `document`, `email`, `phone`, `address`, `notes`, `role`, `code`, `description`, `unit`, `unit_price`, `customer`, `title`, `valid_until`, `items`, `discount`, `intro`, `terms` e `proposal_terms`.
- Quando há filtro por pessoa, ela volta em `people` com o **mesmo** `id` pedido, para o campo continuar escolhido.

**As consultas**, todas numa só fotografia do banco (`snapshot`):

1. **Limites.** Converte os dias e aplica 1 ano. `until` nunca é igual a um registro válido, porque a comparação é estrita.

```sql
SELECT greatest(now() - interval '1 year', $1::date::timestamp AT TIME ZONE 'America/Sao_Paulo') AS "since!",
       coalesce(($2::date + 1)::timestamp AT TIME ZONE 'America/Sao_Paulo', now() + interval '1 day') AS "until!"
```

2. **`actor` e `before`**, cada um por `SELECT … FROM audit_logs WHERE tenant_id = $1 AND id = $2`. Sem linha: 422 `unknown`. O ponto de partida é o **menor** entre (`until`, identificador zero) e (`created_at`, `id`) do registro de `before`. Só um limite superior vai para a consulta.

3. **Quais registros.** Sem filtro de pessoa nem de assunto:

```sql
SELECT id FROM audit_logs
WHERE tenant_id = $1 AND created_at >= $2 AND (created_at, id) < ($3, $4)
ORDER BY created_at DESC, id DESC LIMIT 26
```

Com assunto, 26 de cada ação e depois as 26 mais novas. Com pessoa, a mesma consulta mais `AND a.actor_user_id = $6`; pessoa sem assunto usa todas as ações:

```sql
SELECT e.id FROM unnest($5::text[]) AS wanted(action)
CROSS JOIN LATERAL (
  SELECT a.id, a.created_at FROM audit_logs a
  WHERE a.tenant_id = $1 AND a.action = wanted.action
    AND a.created_at >= $2 AND (a.created_at, a.id) < ($3, $4)
  ORDER BY a.created_at DESC, a.id DESC LIMIT 26
) e
ORDER BY e.created_at DESC, e.id DESC LIMIT 26
```

São três comandos separados de propósito: um só, com "se houver filtro", faria o banco escolher uma estratégia ruim para todos.

4. **As linhas**, por `id = ANY($2)`, com `LEFT JOIN` em `users` (quem fez e a pessoa afetada), `customers`, `catalog_items`, `budgets` e `proposals`, sempre pelo par empresa e identificador.

5. **As pessoas do filtro**, pulando de uma para a outra no índice, em vez de ler o ano inteiro:

```sql
WITH RECURSIVE seen AS (
  (SELECT actor_user_id AS person, id FROM audit_logs
   WHERE tenant_id = $1 AND actor_user_id IS NOT NULL ORDER BY actor_user_id LIMIT 1)
  UNION ALL
  SELECT found.person, found.id FROM seen CROSS JOIN LATERAL (
    SELECT a.actor_user_id AS person, a.id FROM audit_logs a
    WHERE a.tenant_id = $1 AND a.actor_user_id > seen.person ORDER BY a.actor_user_id LIMIT 1
  ) found
)
SELECT seen.id, u.name, NOT EXISTS (
  SELECT 1 FROM tenant_memberships m WHERE m.tenant_id = $1 AND m.user_id = u.id) AS former
FROM seen JOIN users u ON u.id = seen.person ORDER BY u.name, seen.id
```

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `auditoria_so_para_quem_pode` | Dono e Administrador: 200. Vendas e Leitura: 403, e a recusa fica registrada. Outra empresa e empresa inexistente: 404 iguais. Sem sessão: 401 |
| `nada_de_rede_nem_navegador` | Com IP e navegador conhecidos nos pedidos, a resposta inteira não contém o navegador, o código do IP, `request_id`, o identificador de nenhuma pessoa nem o da empresa. O contrato não tem esses nomes |
| `toda_acao_vira_registro` | Faz pela API **as 40 ações** e confere que cada uma volta com `action` preenchida, `by` certo e o `target` da tabela. A lista de feitas é comparada com `TenantAction::ALL`: uma ação nova sem cenário falha |
| `todo_campo_gravado_e_conhecido` | Edita todos os campos de empresa, cliente, contato, item, orçamento e proposta: nenhum fica fora de `AuditField` |
| `filtra_por_assunto` | Cada um dos seis traz as suas ações e nenhuma outra |
| `filtra_por_pessoa` | Só os dela, também depois de sair; `people` traz os que agiram, com `former` certo; o `id` pedido volta |
| `pessoa_e_ponto_de_outra_empresa` | `actor` e `before` com registro de outra empresa e com um inventado: o mesmo 422 |
| `periodo_e_o_dia_de_sao_paulo` | Registros às 23h59 e à 0h00 de São Paulo caem no dia certo; `from` igual a `to` traz o dia todo; `to` antes de `from`, 422 |
| `so_o_ultimo_ano` | Um registro de 366 dias não aparece, nem com `from` antigo, nem com `before`; um de 364 aparece |
| `paginas_sem_pular_nem_repetir` | 60 registros, 30 deles no mesmo instante: três páginas somam os 60, na ordem, com cada filtro. Um registro novo entre a 1ª e a 2ª não muda a 2ª |
| `registro_que_ainda_existe` | Cliente com nome atual e `id`; renomeado, mostra o nome novo; excluído, `id` e `name` nulos; orçamento excluído mostra o número que a auditoria guardou |
| `conta_que_nao_existe` | `by` nulo, e a pessoa fora de `people` |
| `acao_e_formato_desconhecidos` | Gravados direto no banco: 200, com `action` nula ou `details` vazio |
| `access.rs` | Já percorre a rota nova sozinho |

- [x] **Step 2: Ver falhar** `audit::`. **Step 3: Implementar.** **Step 4: Ver passar** `audit::` e `access::`; regerar o contrato e os tipos do site.
- [x] **Step 5: Commit** `feat(api): consulta da auditoria`

### Task 4: A tela

**Files:**

- Create: `apps/web/src/lib/features/audit/{audit.ts,audit-query.ts,AuditFilters.svelte,AuditList.svelte}`, `routes/(app)/t/[slug=slug]/configuracoes/auditoria/{+page.server.ts,+page.svelte}`, com os testes ao lado
- Modify: `routes/(app)/t/[slug=slug]/configuracoes/+page.svelte` (link para a auditoria)

**Interfaces:**

- Consumes: `apiFor`, `failLoad`, `FORBIDDEN_MESSAGE`, `formatDateTime`, `formatCurrency`, `ROLE_LABEL`, `isUuid`, `Field`, `NativeSelect`, `Input`, `EmptyState`, `Breadcrumbs`, `PageHeader`.
- Produces:
  - `describeAudit(entry: AuditEntry, slug: string): Phrase`, com `Phrase = { text: string; href?: string }[]`. O nome do registro é o próprio link, quando ele ainda existe
  - `SENTENCES: Record<TenantAction, (entry) => …>` e `FIELD_LABEL: Record<AuditField, string>`. **É o tipo `Record` que faz a verificação do site falhar** se surgir uma ação ou um campo sem texto
  - `readAuditQuery(url: URL)` e `auditHref(address, query)`, com `pessoa`, `assunto`, `de`, `ate` e `antes`. O que não vale é ignorado, como em `readListQuery`

**A página**

- Em Configurações, um link "Auditoria", para quem tem `audit.read`. O menu não muda: Dono e Administrador já veem Configurações.
- Sem `audit.read`, o servidor do site responde 403 **antes** de chamar a API.
- Título "Auditoria" e o texto: "O que foi feito na empresa no último ano. As respostas que os clientes dão pelo link ficam no histórico de cada proposta."
- Filtros: Pessoa, Assunto, De, Até, com "Filtrar" e "Limpar". É um formulário GET. Um filtro novo volta às mais recentes.
- Lista: a frase, o dia e a hora em São Paulo. "Mais antigas" e "Voltar às mais recentes" são links que mantêm os filtros.
- Vazia: "Nada aconteceu ainda", ou "Nada corresponde aos filtros escolhidos."
- Data final antes da inicial: a mensagem aparece no campo, o que foi escolhido continua ali, e a lista não é pedida.

#### As frases

`Ana` é quem fez. Sem nome, "Alguém que saiu". Entre colchetes, o que só aparece quando existe.

| Ação | Frase |
|---|---|
| `tenant.created` | Ana criou a empresa. |
| `tenant.updated` | Ana mudou o nome da empresa de "X" para "Y". |
| `tenant.profile_updated` | Ana mudou telefone e endereço da empresa. |
| `tenant.logo_updated` · `tenant.logo_removed` | Ana trocou a logo da empresa. · Ana removeu a logo da empresa. |
| `access.denied` | Ana tentou fazer algo sem permissão: mudar o catálogo. |
| `invitation.created` · `resent` · `revoked` | Ana convidou alguém para a função Vendas. · Ana reenviou um convite para a função Vendas. · Ana cancelou um convite para a função Vendas. |
| `invitation.accepted` | Bia aceitou o convite e entrou na função Vendas. |
| `member.role_changed` | Ana mudou a função de Bia de Vendas para Leitura[ e cancelou 2 convites enviados por essa pessoa]. |
| `member.removed` · `member.left` | Ana removeu Bia, da função Vendas[ e cancelou…]. · Bia saiu da empresa. |
| `customer.created` · `updated` | Ana cadastrou o cliente **Padaria Sol**. · Ana mudou telefone e endereço do cliente **Padaria Sol**. |
| `customer.archived` · `restored` · `deleted` | Ana arquivou o cliente **Padaria Sol**. · … desarquivou … · Ana excluiu um cliente. |
| `customer.contact_added` · `contact_updated` · `contact_removed` | Ana incluiu um contato no cliente **Padaria Sol**. · Ana mudou cargo de um contato do cliente **Padaria Sol**. · Ana removeu um contato do cliente **Padaria Sol**. |
| `catalog.created` · `updated` | Ana cadastrou o item **Pintura**. · Ana mudou preço do item **Pintura**[, de R$ 10,00 para R$ 12,00]. |
| `catalog.archived` · `restored` · `deleted` | Como nos clientes, com "o item" e "um item". |
| `budget.created` | Ana criou o **orçamento nº 12**[ a partir do nº 7]. |
| `budget.updated` | Ana mudou itens e desconto do **orçamento nº 12**[. Total de R$ 0,00 para R$ 74,03]. |
| `budget.archived` · `restored` | Ana arquivou o **orçamento nº 12**. · … desarquivou … |
| `budget.deleted` · `exported` | Ana excluiu o orçamento nº 12, de R$ 74,03. · Ana baixou o PDF do **orçamento nº 12**. |
| `proposal.created` · `updated` · `deleted` | Ana criou a **proposta nº 12**[, versão 2]. · Ana mudou validade e condições da **proposta nº 12**. · Ana excluiu o rascunho da proposta nº 12. |
| `proposal.sent` | Ana gerou o link da **proposta nº 12**, de R$ 74,03[, no lugar da versão anterior]. |
| `proposal.link_replaced` · `canceled` | Ana trocou o link da **proposta nº 12**. · Ana cancelou a **proposta nº 12**. |
| `proposal.answered` | Ana registrou a aprovação da **proposta nº 12**. |
| `proposal.exported` | Ana baixou o PDF da **proposta nº 12**. |
| Desconhecida | Outra ação. |

- Um registro excluído depois vira "um cliente que já foi excluído" ou "um item que já foi excluído", sem link. Orçamento e proposta mantêm o número que a auditoria guardou; sem ele, "um orçamento que já foi excluído".
- Se nenhum campo mudado tiver nome, a frase diz "mudou dados de…". Nunca aparece `undefined`, `null` nem o nome interno de um campo.

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `toda ação tem frase` | Percorre `SENTENCES` duas vezes, com todos os detalhes e com nenhum: termina em ponto, começa pelo nome e não contém `undefined`, `null`, `NaN` nem `_` |
| `as frases da tabela` | As da tabela acima, uma a uma |
| `link só para o que existe` | Cliente, item, orçamento e proposta com `id`: endereço certo. Sem `id` e pessoa: só texto |
| `nome com marcação` | Um cliente chamado `<b>x</b>` aparece como texto |
| `readAuditQuery` e `auditHref` | Ida e volta; data, assunto e identificador inválidos são ignorados; filtro novo tira `antes` |
| `load` | Sem `audit.read`: 403 e **nenhuma** chamada à API. Parâmetros repassados com os nomes certos. `actor` ou `before` recusado: 303 sem ele. Datas trocadas: erro no campo, sem chamada |
| Página | Filtros com rótulo; "(saiu)"; "Mais antigas" só com `next`; as duas listas vazias; o texto sobre as respostas pelo link |
| Configurações | O link aparece com `audit.read` e some sem |

- [x] **Step 2: Ver falhar. Step 3: Implementar. Step 4: Ver passar** com `pnpm --filter web test:unit`, `check` e `lint`.
- [x] **Step 5: Provar o critério:** acrescentar uma ação de mentira ao `TenantAction`, regerar o contrato e ver `pnpm run check` falhar. Desfazer.
- [x] **Step 6: Commit** `feat(web): auditoria da empresa`

### Task 5: Ponta a ponta, medidas e o banco de desenvolvimento

**Files:**

- Create: `apps/web/tests/accounts/audit.e2e.ts`
- Modify: `apps/web/tests/accounts/a11y.e2e.ts`, `docs/security/security-test-results.md`

- [x] **Step 1, antes de aplicar no banco de desenvolvimento** (feito em 2026-12-30)**:**
  1. Parar a API e o site.
  2. Fazer uma cópia do banco com `pg_dump` e conferir que o arquivo não está vazio.
  3. Rodar a impressão digital de **antes**, como `postgres`, e guardar as três colunas. Zero eventos com orçamentos no sistema é sinal de usuário errado: parar.
  4. `scripts/api.ps1 migrate`.
  5. Rodar a de **depois**. As três colunas iguais: abrir a API. Diferentes: `.down.sql` e parar.
  6. Abrir um orçamento antigo e olhar o histórico.
- [x] **Step 2: Cenários que falham primeiro**

| Cenário | Verificação |
|---|---|
| "Auditoria" | O Dono convida alguém, que cadastra um cliente e cria um orçamento. O Dono abre a tela, lê as frases, filtra pela pessoa e pelo assunto e abre o cliente pelo link |
| "Sem JavaScript" | Filtrar, "Mais antigas" e voltar |
| "Quem não pode" | Vendas não vê o link e recebe a página de acesso negado pelo endereço |
| "Histórico do orçamento" (já existe em `budgets.e2e.ts`) | Passa sem mudar |
| Acessibilidade | A tela com e sem resultado e com erro na data, nos dois temas, a 375 px e no computador, só com o teclado |

- [x] **Step 3: Ver passar** as suítes inteiras: `cargo test --workspace`, Vitest, `tests/accounts` e `tests/e2e`.
- [x] **Step 4: Medir**, num banco descartável com 500 mil registros de uma empresa: cada consulta da Tarefa 3, com e sem filtros, na primeira página e numa antiga; o tempo de gravar um evento antes e depois dos índices; e a migration. Repetir com `plan_cache_mode = force_generic_plan`. **Se alguma consulta passar de 50 ms, parar e reavaliar.**
- [x] **Step 5: Quebrar de propósito, uma por vez,** e ver um teste falhar: o `NO FORCE`; a conferência da migration; o `id` copiado; a cascata; a gravação em `budget_events`; a permissão da rota; o par empresa e identificador em `actor`; o limite de 1 ano; o fuso; o desempate por `id`.
- [x] **Step 6: Commit** `test: auditoria de ponta a ponta`

### Task 6: Documentação, revisão e fechamento

- [x] **Step 1:** Marcar os critérios do bloco 1 na especificação, cada um com o arquivo que o prova.
- [x] **Step 2:** Atualizar `modelo-de-dados.md` (tabela nova; "o histórico de um orçamento é lido da auditoria" deixa de valer; índices), `security-architecture.md`, `threat-model.md` (quem lê a auditoria), `security-checklist.md`, `security-test-results.md`, `docs/api/openapi.json` e o README. Na especificação da Etapa 5, seção 9.4, uma nota aponta para a mudança. Nenhuma ADR neste bloco: a 0020 é do acesso da administração e da exclusão.
- [x] **Step 3:** Revisão independente da ramificação inteira, com o [foco da revisão](#foco-da-revisão). Corrigir o que for importante, cada item com um teste que falhava antes.
- [x] **Step 4:** Relatório em português simples: o que foi feito, o que não foi verificado e cada decisão com o custo de mudar.
- [x] **Step 5: Commit** `docs: auditoria consultável`

## Critérios de pronto e onde cada um é provado

| Critério da especificação | Tarefa | Prova |
|---|---|---|
| Toda ação tem frase, e um teste falha se surgir uma sem | 2, 3, 4 | Só a lista fechada grava; `Record<TenantAction, …>` no site; `toda_acao_vira_registro`; `toda ação tem frase` |
| Vendas e Leitura, 403; outra empresa, 404 | 3 | `auditoria_so_para_quem_pode`, `access.rs` |
| IP e navegador em nenhuma resposta | 3 | `nada_de_rede_nem_navegador` |
| Histórico idêntico antes e depois | 1, 5 | Conferência da migration; `a_migration_copia_o_historico_igual`; impressão digital no banco de desenvolvimento |
| Histórico não depende mais da auditoria | 1 | `historico_nao_depende_da_auditoria` |
| Página em até 50 ms com 500 mil registros | 5 | Medidas em `security-test-results.md` |

## Fora deste bloco

Apagar auditoria com mais de 1 ano e convites antigos (bloco 4). Ações da administração, "Moxeva" como autor e suspensão (bloco 3). Exportar a auditoria, procurar por texto, avisar por e-mail, ver logins da equipe, mostrar valores antigos de um cliente e juntar as respostas dos clientes na mesma lista. Nenhuma mudança no histórico das propostas.

## Escolhas

**As duas recomendações foram aprovadas em 2026-12-30**. Da mais cara para a mais barata de mudar depois.

**1. Como andar pela lista.** Números de página, como nas outras telas, ou um botão "Mais antigas"?
- *Para quem usa:* com o botão, a tela não mostra o total nem deixa pular para a página 40. Para achar algo antigo, usa-se o filtro de data.
- *Aprovado em 2026-12-30:* o botão. A tela continua rápida mesmo com centenas de milhares de registros. Com números, no meu teste, ela passou do tempo máximo que combinamos.
- *Mudar depois:* médio. Muda a consulta e a tela, sem perder dados.

**2. Mostrar o nome do cliente e do item nas frases.** "Ana mudou o telefone do cliente **Padaria Sol**", ou só "de um cliente", como estava no exemplo da especificação?
- *Para quem usa:* sem o nome, é preciso clicar em cada linha para saber de quem se trata. Só Dono e Administrador veem a tela, e os dois já veem todos os clientes.
- *Aprovado em 2026-12-30:* mostrar. O nome é o **atual**, lido do cadastro na hora, e não fica guardado na auditoria. Se o cliente for excluído, a frase diz "um cliente que já foi excluído"; depois do bloco 5, um cliente anonimizado aparecerá assim também aqui.
- *Mudar depois:* barato. São textos.
