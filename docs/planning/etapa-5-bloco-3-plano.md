# Etapa 5, bloco 3 — Propostas por link: plano de implementação

> **Situação:** liberado em 2026-12-26. Valem as escolhas escritas neste plano, inclusive as seis do fim, que ainda serão conferidas. As regras do banco foram ensaiadas em `app_test` e desfeitas ([resultados](#ensaio-no-banco)); nada do código foi escrito.
>
**Objetivo:** mandar uma proposta por link, o cliente ler e responder sem cadastro, e a empresa ter certeza do que foi aprovado, por quem e quando.

**Arquitetura:** um módulo novo na API, `proposals`. Enquanto é rascunho, a proposta lê os itens do orçamento; ao gerar o link, tudo é congelado num documento JSON (ADR-0019), e um gatilho no banco impede que ele mude. Quem tem o link entra num terceiro contexto do banco (ADR-0018), por um tipo próprio, `ProposalLinkTx`, que só sabe ler, marcar como vista e responder. A página do cliente é montada no servidor e funciona sem JavaScript.

**Stack:** a do bloco 2. **Nenhuma biblioteca nova**, nem recurso novo das que já existem: `hmac`, `sha2` e `getrandom` já estão no projeto, e o fuso de São Paulo é calculado pelo PostgreSQL, porque o `time` não traz a tabela de fusos.

**Especificação:** [etapa-5-modulos-comerciais.md](../specs/etapa-5-modulos-comerciais.md), seções 4.3 (itens 5, 6 e 8), 4.4, 4.5, 4.6 (sem a logo), 5, 6, 9, 10, 11, 12, 13 (**bloco 3**), 14 e 15. ADRs: 0001, 0006, 0018 e 0019.

**Depende de:** bloco 2 terminado, com o commit `f8e9916` (API) e as Tarefas 6 a 8 do [plano dele](etapa-5-bloco-2-plano.md) (telas). Os arquivos do site citados aqui foram conferidos com as telas prontas.

## Restrições globais

- Valem as restrições dos planos dos blocos [1](etapa-5-bloco-1-plano.md#restrições-globais) e [2](etapa-5-bloco-2-plano.md#restrições-globais): SQL só por macros em `src/`, sem `unwrap` fora de testes, textos em português, só tokens de estilo do projeto, nunca `tenant_id` nem `user_id` em corpo, resposta ou endereço, decimais como texto.
- **O token** só existe na resposta de "gerar", "copiar" e "trocar" link, no endereço `/p/<token>` e no corpo das três chamadas públicas. Nunca em URL da API, log, auditoria, evento, mensagem de erro, e-mail ou resposta para quem não tem `proposals.write`.
- **"Hoje" é o dia em São Paulo, e quem diz é o banco** (`app_today()`). Nem a API nem o navegador decidem se uma proposta venceu.
- Uma proposta vale **até o fim do dia** da validade. Validade entre hoje e 1 ano, inclusive.
- Tamanhos, em caracteres: título 120, apresentação 5.000, condições 10.000, nome de quem responde 80, motivo ou observação 1.000. Dados da empresa: razão social 120, e-mail 254, telefone 8 a 30.
- Limites: **20** versões por orçamento; páginas públicas **120 em 1 min** por IP; responder, **10 em 15 min** por link.
- `/p/[token]` abaixo de **100 KB** de JavaScript inicial (gzip), e funciona inteira sem ele. Tema claro sempre.
- No banco, listas em até 50 ms, inclusive com o filtro de situação.
- WCAG 2.2 AA nos dois temas (na página do cliente, só o claro), a partir de 375 px.
- Uma suíte pesada por vez. A API e o site abertos nos terminais param antes da Tarefa 1. Commits: um por tarefa. Feito na nuvem, o trabalho fica numa ramificação própria, que só entra na `main` depois da conferência.

## Ordem de execução

Cada compilação da API leva cerca de 10 minutos. O plano prevê **duas** até a API ficar pronta, mais as que os erros pedirem:

1. **Ensaio no banco**, com a migration deste plano, numa transação desfeita. Nada segue antes de ele sair como esperado.
2. Os testes das Tarefas 1 a 6 são escritos juntos, com os tipos novos como esqueletos que devolvem erro. A migration é aplicada antes, por causa das macros do SQLx. **Compilação 1:** ver falhar.
3. Implementação das Tarefas 1 a 6. **Compilação 2:** ver passar. Só então um commit por tarefa.
4. Enquanto a API compila, escrevo os testes e as telas das Tarefas 7 a 9.
5. Com a API pronta, ela é revisada enquanto os testes do site rodam.

## Diferenças em relação à especificação

Conferidas no código ou no texto. A lista completa, numerada, com o que ficou contraditório ou em aberto está em [Contradições e lacunas](#contradições-e-lacunas-da-especificação). As que mudam o que se vai construir:

**Não funcionaria como está escrito**

- **`closed_at` de uma vencida não pode ser a meia-noite seguinte.** "Fim da validade" à 00:00 do dia 1º cairia no dia seguinte ao do vencimento, e o painel do bloco 4 contaria no dia errado. Fica o último microssegundo do dia (`app_day_end`). Se errado: trocar uma função.
- **Os eventos não podem ser apagados em cascata.** O gatilho que impede apagar eventos dispara por comando, mesmo sem nenhuma linha: com `ON DELETE CASCADE`, excluir um rascunho falharia, e excluir qualquer empresa também. A chave dos eventos aponta só para a proposta, sem cascata. Se errado: o ensaio mostra.
- **`actor_user_id` dos eventos não tem chave para `users`.** Um `SET NULL` seria uma mudança num registro que só aceita inserção. É a mesma escolha da auditoria: o nome some se a conta deixar de existir, e o registro fica. Se errado: a Etapa 6 decide sobre contas excluídas.
- **A chave de desenvolvimento é gravada no `.env` pelo script, e não pela API.** A API não deve escrever em arquivos de configuração. `dev-env.ps1` sorteia `SHARE_LINK_KEY` na primeira vez e a guarda. Sem a variável e fora de produção, a API usa uma chave da execução e avisa no log, como já faz com `AUDIT_IP_KEY`. Se errado: copiar link pede a troca depois de reiniciar.
- **O documento congelado precisa guardar mais do que o cliente vê.** Com a proposta aprovada, a página do orçamento e a duplicação usam o conteúdo aprovado, e ele inclui título, observações, validade e ligação com o catálogo do orçamento. Isso vai numa parte `source` do documento, que **nunca** sai nas respostas públicas. Se errado: propostas já enviadas não teriam esses dados.

**Decisões que a especificação deixa em aberto**

- **"Vencida" é calculada** a partir da validade. Só é gravada quando sai uma versão nova, para liberar a vaga de "uma enviada por orçamento". Não há tarefa agendada. Se errado: nada se perde, a data é a mesma.
- **Cancelar ou trocar por versão nova apaga `link_id` e `link_hash`.** O link deixa de existir, em vez de ser recusado por uma regra: é o que torna a resposta igual à de um inventado. Se errado: não dá para saber depois qual link era, só que foi enviado.
- **Trocar o link vale também depois de aprovada ou recusada**, porque ele continua mostrando valores e pode ter vazado. Se errado: tirar dois estados de uma lista.
- **O filtro por situação é exato**, igual ao rótulo na tela, com uma opção a mais: `open` ("Aguardando resposta"), que junta Enviada e Visualizada. Orçamentos ganham também `none` ("Sem proposta"). Se errado: um valor a menos.
- **Rótulos:** o site já tinha "Rejeitada" e "Expirada", da Etapa 3. Valem os da especificação: **Recusada** e **Vencida**, e entra **Cancelada**, com a cor de Rascunho. Se errado: dois textos.
- **Busca de propostas:** procura no número e no título do **orçamento** e nos dados do cliente, que já têm `search_text`. O título próprio da proposta não entra. Se errado: uma coluna `search_text` a mais.
- **Visualização sem JavaScript não conta.** É o preço de não contar as prévias automáticas. Se errado: não há outro sinal confiável.

## Foco da revisão

Cinco situações que machucam quem usa e que um teste comum deixaria passar:

1. **O cliente toca em Aprovar, a internet cai, e ele toca de novo.** A primeira resposta foi gravada. A segunda recebe 409, e a página precisa mostrar "Aprovada por Maria Souza", nunca um erro que o faça achar que não valeu. Tarefas 5 e 9.
2. **O cliente está lendo quando a empresa troca o link ou envia a versão 2.** Tocar em Aprovar não pode registrar nada, nem parecer que registrou. A página diz as duas coisas: o link não vale mais e **a resposta não foi registrada**. Tarefas 5 e 9.
3. **Responder no último dia, perto da meia-noite, ou num celular em outro fuso.** 23h59 em São Paulo vale; 00h00, não. A data escrita na página tem de ser a mesma para quem está em Manaus ou em Lisboa. E quem perdeu o prazo com a página aberta lê que venceu, sem os valores continuarem à mostra. Tarefas 1, 5 e 9.
4. **O vendedor muda o orçamento depois de enviar, e o cliente aprova a versão antiga.** Lista, página do orçamento, página do cliente e cópia têm de mostrar o total aprovado. Se alguém estava com o editor aberto, salvar é recusado com explicação, e o que foi digitado não some em silêncio. Tarefas 6 e 8.
5. **A equipe acha que o cliente viu ou aprovou quando não foi ele.** Prévia do WhatsApp, página pré-carregada, aba aberta em segundo plano e alguém da própria empresa não contam como visualização. Uma resposta registrada pela empresa nunca aparece como aceite do cliente, em nenhuma tela. Tarefas 4, 5, 8 e 9.

## Contrato de erros

Acrescenta aos dos blocos 1 e 2. `title` é o da API; a última coluna é o que a pessoa lê no site.

| Status | `type` | Quando | Texto no site |
|---|---|---|---|
| 409 | `draft-exists` | Criar com um rascunho já aberto; traz `existing.id` | A tela abre o rascunho que existe |
| 409 | `already-approved` | Criar, editar rascunho ou enviar depois de uma aprovação; editar o orçamento | "Uma proposta deste orçamento já foi aprovada. Para mudar algo, duplique o orçamento." |
| 409 | `proposal-limit` | O orçamento já tem 20 versões | "Este orçamento já tem 20 versões, o máximo por enquanto. Duplique-o para continuar." |
| 409 | `not-draft` | Editar, excluir ou enviar o que não é rascunho | "Esta proposta já foi enviada e não muda mais." |
| 409 | `proposal-closed` | Trocar link, cancelar ou registrar resposta fora do prazo ou do estado | "Esta proposta não está mais em aberto." |
| 409 | `budget-archived` | Criar ou enviar de um orçamento arquivado | "O orçamento está arquivado. Desarquive-o antes." |
| 409 | `proposal-sent` | Arquivar orçamento com proposta em aberto | "Há uma proposta esperando resposta. Cancele-a antes de arquivar." |
| 409 | `has-proposals` | Excluir orçamento com qualquer proposta, até rascunho | "Este orçamento tem proposta, então só pode ser arquivado." Se só houver rascunho: "Exclua o rascunho da proposta antes." |
| 409 | `link-key-changed` | Copiar um link feito com outra chave | "Este link continua funcionando para o cliente, mas não dá mais para copiá-lo. Troque o link para ter um novo." |
| 409 | `stale` | Já existe. No envio, vale para as duas revisões | "O orçamento ou a proposta mudou depois que você abriu esta página. Confira de novo antes de gerar o link." |
| 404 | `invalid-link` | Já existe. Link trocado, cancelado, substituído, inventado ou malformado | [Página do cliente](#textos-da-página-do-cliente) |
| 409 | `already-answered` | Responder o que já tem resposta | Idem |
| 409 | `proposal-expired` | Responder depois da validade | Idem |
| 403 | `member-view` | Alguém da empresa responde pelo link | Idem |
| 429 | `rate-limited` | O que já existe | "Tentativas demais. Tente de novo em N minutos." |

| Campo | Códigos |
|---|---|
| `title` | `required`, `too_long`, `invalid_characters` |
| `intro` · `terms` · `note` | `too_long`, `invalid_characters` |
| `valid_until` | `invalid_date` ao salvar. Só ao enviar: `required` "Diga até quando a proposta vale.", `past` "A validade já passou.", `too_far` "Use uma data de até 1 ano." |
| `items` | `required` "Adicione pelo menos um item ao orçamento." |
| `name` | os de `person_name`: `required`, `too_long`, `invalid_characters`, `invisible_characters` |
| `decision` | valor fora de `approved` e `rejected` → 422 |
| `note` com `approved`, na rota pública | `not_allowed` |
| `customer_id`, no orçamento | `locked` "O cliente não muda depois do primeiro envio." |
| `legal_name` · `document` · `email` · `phone` · `address.*` · `proposal_terms` | os do cadastro de clientes |

## Corridas e ordem das travas

**Ordem única, de fora para dentro:** orçamento → propostas dele, da menor para a maior versão → cliente → itens do catálogo → contador. As ações sobre uma proposta só (editar rascunho, trocar link, cancelar, registrar resposta) prendem só a linha dela. O contexto do link também só prende a própria linha. Ninguém prende uma proposta e depois um orçamento, então não há espera em círculo.

Toda ação relê estado, validade e revisão **depois** da trava.

| Corrida | Quem ganha | O outro recebe | Como |
|---|---|---|---|
| Aprovar × aprovar | O primeiro | 409 `already-answered` | `UPDATE … WHERE status = 'sent'`: o segundo espera e o banco confere a linha de novo |
| Aprovar × empresa envia versão nova | Quem prender a linha antes | Cliente: 404. Empresa: 409 `already-approved`, e nada é enviado | O envio prende todas as versões e relê os estados |
| Recusar × empresa envia versão nova | Quem prender antes | Se recusou antes, a versão nova **sai** normalmente | Só a aprovação impede o envio |
| Aprovar × trocar link ou cancelar | Quem prender antes | Cliente: 404. Empresa, ao cancelar: 409 `proposal-closed` | Link apagado ou trocado deixa a linha fora do alcance |
| Aprovar pelo link × empresa registra resposta | Quem prender antes | 409 `already-answered` ou `proposal-closed` | Mesma linha |
| Editar o orçamento × aprovar | Os dois valem | — | A edição não prende propostas. Se a aprovação chegar no meio, a linha do orçamento muda, mas ninguém mais a vê: tudo mostra o documento aprovado |
| Editar o orçamento × enviar | Quem prender o orçamento antes | Envio: 409 `stale`. Edição: passa, e fica para a versão seguinte | `budget_revision` |
| Trocar o cliente do orçamento × enviar | Quem prender o orçamento antes | Troca: 422 `locked`. Envio: 409 `stale` | A trava do orçamento |
| Dois criam rascunho juntos | O primeiro | 409 `draft-exists` com o `id` do outro | Trava do orçamento; índice único como rede |
| Enviar × enviar o mesmo rascunho | O primeiro | 409 `not-draft` | Trava do orçamento |
| Arquivar ou excluir o orçamento × criar ou enviar | Quem prender antes | `budget-archived`, `proposal-sent`, `has-proposals` ou 404 | Trava do orçamento; chave composta como rede |
| Meia-noite no meio do pedido | Vale a hora em que o pedido **começou** no banco | — | `now()` é o início da transação |
| Revogar enquanto o cliente lê | A revogação, na hora | A página já aberta continua na tela dele; qualquer ação dá 404 | Não dá para apagar o que já foi lido |
| Duas primeiras visualizações juntas | Uma | A outra só atualiza a data da última | `WHERE first_viewed_at IS NULL`; índice único como rede |

---

## A migration

`database/migrations/20261226000001_proposals.up.sql`. **Ainda não ensaiada.**

```sql
-- Propostas, link do cliente e dados da empresa (especificação da Etapa 5, seções 4.4 a 4.6, 6 e 9).

-- Hoje em São Paulo. now() é o início da transação: um pedido que começou às 23h59 vale.
CREATE FUNCTION app_today() RETURNS date
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT (now() AT TIME ZONE 'America/Sao_Paulo')::date
$$;

-- Último instante do dia em São Paulo. Não é a meia-noite seguinte, que já é outro dia.
CREATE FUNCTION app_day_end(day date) RETURNS timestamptz
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT ((day + 1)::timestamp AT TIME ZONE 'America/Sao_Paulo') - interval '1 microsecond'
$$;

-- Situação mostrada. Definida uma vez só, para lista, filtro, página e painel concordarem.
CREATE FUNCTION proposal_state(status text, valid_until date, first_viewed_at timestamptz)
RETURNS text
LANGUAGE sql STABLE PARALLEL SAFE AS $$
  SELECT CASE
    WHEN status <> 'sent' THEN status
    WHEN valid_until < app_today() THEN 'expired'
    WHEN first_viewed_at IS NOT NULL THEN 'viewed'
    ELSE 'sent'
  END
$$;

GRANT EXECUTE ON FUNCTION app_today(), app_day_end(date),
  proposal_state(text, date, timestamptz) TO app_user, app_admin;

ALTER TABLE tenants
  ADD COLUMN legal_name text CHECK (char_length(legal_name) BETWEEN 1 AND 120),
  ADD COLUMN document text CHECK (document ~ '^([0-9]{11}|[0-9A-Z]{12}[0-9]{2})$'),
  ADD COLUMN email citext CHECK (char_length(email::text) BETWEEN 3 AND 254),
  ADD COLUMN phone text CHECK (char_length(phone) BETWEEN 8 AND 30),
  ADD COLUMN address jsonb,
  ADD COLUMN proposal_terms text CHECK (char_length(proposal_terms) BETWEEN 1 AND 10000);

CREATE TABLE proposals (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  budget_id uuid NOT NULL,
  version smallint NOT NULL CHECK (version BETWEEN 1 AND 20),
  status text NOT NULL DEFAULT 'draft'
    CHECK (status IN ('draft', 'sent', 'approved', 'rejected', 'expired', 'canceled')),
  title text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 120),
  intro text CHECK (char_length(intro) BETWEEN 1 AND 5000),
  terms text CHECK (char_length(terms) BETWEEN 1 AND 10000),
  valid_until date,
  -- O que o cliente recebeu, por inteiro (ADR-0019). Um rascunho ainda não tem.
  document jsonb,
  total numeric(14, 2) CHECK (total >= 0),
  -- O link é refeito de link_id com a chave da API. Do link em si, só o SHA-256.
  link_id uuid,
  link_hash bytea UNIQUE CHECK (octet_length(link_hash) = 32),
  sent_by uuid REFERENCES users ON DELETE SET NULL,
  sent_at timestamptz,
  first_viewed_at timestamptz,
  last_viewed_at timestamptz,
  closed_at timestamptz,
  -- Só o cliente, pelo link, preenche o nome. Vazio numa resposta: a empresa registrou.
  decision_name text CHECK (char_length(decision_name) BETWEEN 1 AND 80),
  decision_note text CHECK (char_length(decision_note) BETWEEN 1 AND 1000),
  created_by uuid REFERENCES users ON DELETE SET NULL,
  revision integer NOT NULL DEFAULT 1,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK ((status = 'draft') = (document IS NULL)),
  CHECK ((status = 'draft') = (total IS NULL)),
  CHECK ((status = 'draft') = (sent_at IS NULL)),
  CHECK (status = 'draft' OR valid_until IS NOT NULL),
  CHECK ((status IN ('draft', 'canceled')) = (link_hash IS NULL)),
  CHECK ((link_id IS NULL) = (link_hash IS NULL)),
  CHECK ((status IN ('draft', 'sent')) = (closed_at IS NULL)),
  CHECK (status IN ('approved', 'rejected')
         OR (decision_name IS NULL AND decision_note IS NULL)),
  CHECK ((first_viewed_at IS NULL) = (last_viewed_at IS NULL)),
  CHECK (last_viewed_at >= first_viewed_at),
  CHECK (status <> 'draft' OR first_viewed_at IS NULL),
  UNIQUE (tenant_id, id),
  UNIQUE (tenant_id, budget_id, version),
  -- NO ACTION: orçamento com proposta não se exclui.
  CONSTRAINT proposals_budget_fk
    FOREIGN KEY (tenant_id, budget_id) REFERENCES budgets (tenant_id, id)
);
CREATE UNIQUE INDEX proposals_draft_idx ON proposals (tenant_id, budget_id)
  WHERE status = 'draft';
CREATE UNIQUE INDEX proposals_live_idx ON proposals (tenant_id, budget_id)
  WHERE status IN ('sent', 'approved');

-- A história da proposta, que dura tanto quanto ela. Sem cascata e sem chave para pessoas: as duas
-- mudariam linhas que só aceitam inserção.
CREATE TABLE proposal_events (
  id uuid PRIMARY KEY,
  tenant_id uuid NOT NULL,
  proposal_id uuid NOT NULL,
  type text NOT NULL CHECK (type IN
    ('sent', 'link_replaced', 'viewed', 'approved', 'rejected', 'canceled', 'superseded')),
  -- Vazio: foi alguém com o link.
  actor_user_id uuid,
  ip_hash bytea NOT NULL CHECK (octet_length(ip_hash) = 32),
  user_agent text CHECK (char_length(user_agent) <= 300),
  created_at timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (tenant_id, proposal_id) REFERENCES proposals (tenant_id, id)
);
CREATE INDEX proposal_events_proposal_idx
  ON proposal_events (tenant_id, proposal_id, created_at DESC);
-- Só a troca de link se repete.
CREATE UNIQUE INDEX proposal_events_once_idx ON proposal_events (tenant_id, proposal_id, type)
  WHERE type <> 'link_replaced';

CREATE TRIGGER proposal_events_append_only
  BEFORE UPDATE OR DELETE OR TRUNCATE ON proposal_events
  FOR EACH STATEMENT EXECUTE FUNCTION forbid_change();

-- Vale para todos, até para a dona das tabelas: o que foi enviado não muda.
CREATE FUNCTION guard_proposal() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
  by_link boolean := app_current_token_hash() IS NOT NULL;
  in_time boolean := coalesce(OLD.valid_until >= app_today(), false);
  -- Uma coluna nova já nasce congelada, porque não está nesta lista.
  may_change text[] := ARRAY['status', 'link_id', 'link_hash', 'sent_by', 'created_by',
    'first_viewed_at', 'last_viewed_at', 'closed_at', 'decision_name', 'decision_note',
    'updated_at'];
BEGIN
  IF TG_OP = 'DELETE' THEN
    IF OLD.status <> 'draft' THEN
      RAISE EXCEPTION 'proposta enviada não pode ser excluída';
    END IF;
    RETURN OLD;
  END IF;

  -- Excluir a conta de alguém só esvazia o autor.
  IF NEW.created_by IS DISTINCT FROM OLD.created_by AND NEW.created_by IS NOT NULL THEN
    RAISE EXCEPTION 'o autor da proposta não muda';
  END IF;

  IF OLD.status = 'draft' THEN
    IF NEW.status NOT IN ('draft', 'sent') THEN
      RAISE EXCEPTION 'um rascunho só pode ser enviado';
    END IF;
    IF NEW.status = 'sent'
       AND (NEW.valid_until < app_today() OR NEW.first_viewed_at IS NOT NULL) THEN
      RAISE EXCEPTION 'proposta enviada fora das regras';
    END IF;
    RETURN NEW;
  END IF;

  IF to_jsonb(NEW) - may_change IS DISTINCT FROM to_jsonb(OLD) - may_change THEN
    RAISE EXCEPTION 'o conteúdo de uma proposta enviada não muda';
  END IF;
  IF NEW.sent_by IS DISTINCT FROM OLD.sent_by AND NEW.sent_by IS NOT NULL THEN
    RAISE EXCEPTION 'quem enviou a proposta não muda';
  END IF;

  IF NEW.status <> OLD.status AND NOT (OLD.status = 'sent' AND CASE NEW.status
      WHEN 'approved' THEN in_time
      WHEN 'rejected' THEN in_time
      WHEN 'canceled' THEN in_time AND NOT by_link
      WHEN 'expired' THEN NOT in_time AND NOT by_link
      ELSE false END) THEN
    RAISE EXCEPTION 'a proposta não pode ir de % para %', OLD.status, NEW.status;
  END IF;

  IF OLD.status <> 'sent' AND
     (NEW.closed_at, NEW.decision_name, NEW.decision_note, NEW.first_viewed_at,
      NEW.last_viewed_at) IS DISTINCT FROM
     (OLD.closed_at, OLD.decision_name, OLD.decision_note, OLD.first_viewed_at,
      OLD.last_viewed_at) THEN
    RAISE EXCEPTION 'a proposta já foi encerrada';
  END IF;

  IF by_link THEN
    IF (NEW.link_id, NEW.link_hash, NEW.sent_by) IS DISTINCT FROM
       (OLD.link_id, OLD.link_hash, OLD.sent_by) THEN
      RAISE EXCEPTION 'quem tem o link não o troca';
    END IF;
    IF OLD.first_viewed_at IS NOT NULL
       AND NEW.first_viewed_at IS DISTINCT FROM OLD.first_viewed_at THEN
      RAISE EXCEPTION 'a primeira visualização não muda';
    END IF;
  ELSE
    IF NEW.decision_name IS DISTINCT FROM OLD.decision_name THEN
      RAISE EXCEPTION 'só o cliente assina a resposta';
    END IF;
    IF (NEW.first_viewed_at, NEW.last_viewed_at) IS DISTINCT FROM
       (OLD.first_viewed_at, OLD.last_viewed_at) THEN
      RAISE EXCEPTION 'só quem abre o link conta como visualização';
    END IF;
    IF (NEW.link_id, NEW.link_hash) IS DISTINCT FROM (OLD.link_id, OLD.link_hash)
       AND NEW.status <> 'canceled'
       AND NOT (NEW.status = OLD.status
                AND (OLD.status IN ('approved', 'rejected')
                     OR (OLD.status = 'sent' AND in_time))) THEN
      RAISE EXCEPTION 'o link de uma proposta encerrada não muda';
    END IF;
  END IF;
  RETURN NEW;
END;
$$;

-- Gatilhos rodam em ordem alfabética: este vem antes de proposals_updated_at.
CREATE TRIGGER proposals_guard BEFORE UPDATE OR DELETE ON proposals
  FOR EACH ROW EXECUTE FUNCTION guard_proposal();
CREATE TRIGGER proposals_updated_at BEFORE UPDATE ON proposals
  FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE proposals ENABLE ROW LEVEL SECURITY;
ALTER TABLE proposals FORCE ROW LEVEL SECURITY;
ALTER TABLE proposal_events ENABLE ROW LEVEL SECURITY;
ALTER TABLE proposal_events FORCE ROW LEVEL SECURITY;

CREATE POLICY proposals_active ON proposals TO app_user
  USING (tenant_id = (SELECT app_current_tenant()))
  WITH CHECK (tenant_id = (SELECT app_current_tenant()));
-- Quem tem o link lê a própria proposta, e nada mais.
CREATE POLICY proposals_by_link ON proposals FOR SELECT TO app_user
  USING (link_hash = (SELECT app_current_token_hash()));
-- Marca como vista e responde, enquanto está enviada e no prazo.
CREATE POLICY proposals_answer ON proposals FOR UPDATE TO app_user
  USING (link_hash = (SELECT app_current_token_hash())
         AND status = 'sent' AND valid_until >= (SELECT app_today()))
  WITH CHECK (link_hash = (SELECT app_current_token_hash())
              AND (status = 'sent'
                   OR (status IN ('approved', 'rejected') AND decision_name IS NOT NULL)));

CREATE POLICY proposal_events_read ON proposal_events FOR SELECT TO app_user
  USING (tenant_id = (SELECT app_current_tenant()));
-- A empresa sempre assina o que faz, e não inventa uma visualização.
CREATE POLICY proposal_events_company ON proposal_events FOR INSERT TO app_user
  WITH CHECK (tenant_id = (SELECT app_current_tenant())
              AND actor_user_id IS NOT NULL AND type <> 'viewed');
-- Quem tem o link só registra o que a própria proposta já diz que aconteceu.
CREATE POLICY proposal_events_link ON proposal_events FOR INSERT TO app_user
  WITH CHECK (actor_user_id IS NULL AND EXISTS (
    SELECT 1 FROM proposals p
    WHERE p.tenant_id = proposal_events.tenant_id
      AND p.id = proposal_events.proposal_id
      AND p.link_hash = (SELECT app_current_token_hash())
      AND ((proposal_events.type = 'viewed' AND p.first_viewed_at IS NOT NULL)
           OR (proposal_events.type IN ('approved', 'rejected')
               AND proposal_events.type = p.status AND p.decision_name IS NOT NULL))));

-- Toda proposta nasce rascunho: a situação, o documento e o link não entram na criação.
GRANT SELECT, DELETE,
  INSERT (id, tenant_id, budget_id, version, title, intro, terms, valid_until, created_by),
  UPDATE (status, title, intro, terms, valid_until, document, total, link_id, link_hash, sent_by,
          sent_at, first_viewed_at, last_viewed_at, closed_at, decision_name, decision_note,
          revision)
  ON proposals TO app_user;
GRANT SELECT, INSERT ON proposal_events TO app_user;
GRANT UPDATE (legal_name, document, email, phone, address, proposal_terms) ON tenants TO app_user;

INSERT INTO permissions (key, description) VALUES
  ('proposals.write', 'Criar, enviar e encerrar propostas');
INSERT INTO role_permissions (role_key, permission_key) VALUES
  ('owner', 'proposals.write'), ('admin', 'proposals.write'), ('sales', 'proposals.write');
```

`down`, nesta ordem: linhas de `role_permissions` e `permissions`; `DROP TABLE proposal_events, proposals`; `DROP FUNCTION guard_proposal, proposal_state, app_day_end, app_today`; as seis colunas de `tenants` (as permissões por coluna vão junto).

Consequências aceitas:
- Uma empresa com proposta enviada **não pode ser excluída**, nem pela dona das tabelas. A especificação já deixa isso para a Etapa 6.
- A trava do orçamento depois da aprovação é da API, com a linha presa. O banco garante o documento aprovado, que é o que todas as telas mostram.

---

### Task 1: Tabelas, regras do banco, permissão e contexto do link

**Files:**
- Create: `database/migrations/20261226000001_proposals.up.sql` e `.down.sql`, `apps/api/src/modules/tenants/proposal_link.rs`
- Modify: `modules/tenants/{mod.rs,context.rs,role.rs,access.rs}`, `modules/auth/access.rs`, `shared/{token.rs,config.rs,audit.rs,rate_limit.rs,error.rs}`, `app.rs`, `cli.rs`, `.env.example`, `compose.yaml`, `scripts/dev-env.ps1`, `apps/web/scripts/e2e-api.ts`, `docs/setup/ambiente-de-desenvolvimento.md`
- Test: `apps/api/tests/api/proposals_schema.rs` (novo), `tests/api/{tenant_isolation.rs,access.rs,main.rs,common/mod.rs,common/app.rs}`, testes de unidade em `config.rs` e `token.rs`

**Interfaces:**
- Produces:
  - Tudo da [migration](#a-migration)
  - `Permission::ProposalsWrite` (`proposals.write`), para Dono, Administrador e Vendas, e o marcador `ProposalsWrite`. `Permission::ALL` passa a 8
  - `Settings.share_link_key: Secret`, de `SHARE_LINK_KEY` (ou `_FILE`): pelo menos 32 caracteres; obrigatória em produção; fora dela, sem a variável, uma por execução, com aviso no log
  - `Token::derive(key: &Secret, link_id: Uuid) -> Result<Token, AppError>`: HMAC-SHA256 de `"moxeva:proposta:v1:"` seguido dos 16 bytes do `link_id`, em 64 letras hexadecimais. `Token::hash()`, que já existe, dá o que vai para o banco
  - `audit::hash_ip` passa a `pub(crate)`, para os eventos usarem a mesma proteção
  - `PROPOSAL_ANSWER: Limit`, 10 em 15 min
  - `auth::access::Visitor { context: RequestContext, user_id: Option<Uuid> }`: extrator das rotas públicas de proposta. Gasta `PUBLIC_IP` uma vez. Cookie válido traz a pessoa; ausente, inventado ou vencido é o mesmo que ninguém, **nunca 401**. Não renova a sessão
  - `UserTx::belongs_to(&mut self, tenant_id: Uuid) -> Result<Option<String>, AppError>`: o `slug`, se a pessoa participa
  - `ProposalLinkTx`, sem `conn()`, sem `enter()` e sem nenhum método que devolva um `TenantTx` ou um `TenantContext`:

```rust
/// O que a API lê com o link. `document` vem vazio se a proposta venceu.
pub struct LinkedProposal {
    pub id: Uuid, pub tenant_id: Uuid, pub sent_by: Option<Uuid>,
    pub state: ProposalState, pub company: String, pub number: i32, pub valid_until: Date,
    pub document: Option<String>, pub closed_at: Option<OffsetDateTime>,
    pub decision_name: Option<String>,
}
pub struct Trace { pub ip_hash: [u8; 32], pub user_agent: Option<String> }

impl ProposalLinkTx {
    /// Vazio se o link foi trocado, cancelado ou inventado: não há como saber qual.
    pub async fn begin(db: &PgPool, token: &Token) -> Result<Option<Self>, AppError>;
    pub fn proposal(&self) -> &LinkedProposal;
    pub async fn mark_viewed(self, trace: &Trace) -> Result<(), AppError>;
    /// Falso se, na hora de gravar, a proposta já não aceitava resposta.
    pub async fn answer(self, decision: Decision, name: &str, note: Option<&str>, trace: &Trace)
        -> Result<bool, AppError>;
}
```

`switch` e `Scope` passam a `pub(super)`. O número e o nome da empresa vêm de dentro do documento congelado, lidos no banco (`document->'company'->>'name'`), para uma vencida nem trazer o resto até a API.

**Regras dos métodos**

1. `mark_viewed`: `UPDATE` com `first_viewed_at IS NULL`; se mudou uma linha, insere o evento `viewed`. Se não mudou, atualiza só `last_viewed_at`. Fora do prazo ou já respondida, nada muda e não é erro.
2. `answer`: um `UPDATE` com `status = 'sent'` e o prazo na condição. Uma linha: insere o evento e confirma. Nenhuma: devolve `false` sem gravar.
3. Os eventos do link são inseridos sem `ON CONFLICT` e sem `RETURNING`: os dois pedem uma leitura que esse contexto não tem.

**A chave em desenvolvimento.** `dev-env.ps1`, se `SHARE_LINK_KEY` faltar ou estiver vazia no `.env`: sorteia 32 bytes com `RandomNumberGenerator`, grava 64 letras hexadecimais na linha que existe ou numa nova, e diz só "Chave dos links criada no .env", sem mostrá-la. `e2e-api.ts` sorteia uma por execução. `compose.yaml` repassa `${SHARE_LINK_KEY:-}`. `.env.example` traz a variável vazia, com o aviso de que trocá-la impede copiar os links já enviados.

- [ ] **Step 0: Ensaio no banco** ([lista](#ensaio-no-banco)). Se uma regra sair diferente, corrigir a migration **neste plano** antes de seguir.
- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `CASES` de isolamento | De 10 para 12 tabelas: `proposals` (`INSERT` de rascunho no orçamento da empresa) e `proposal_events` (tipo `sent`, com pessoa e `ip_hash` de 32 bytes). Os testes gerais passam a cobrir as duas, inclusive no contexto de um convite |
| `MATRIX` e `Permission::ALL` | `proposals.write` para as três funções |
| `access.rs` | Os mínimos sobem para **49** rotas de empresa e **70** no total: 12 de empresa e 3 públicas a mais, somando as Tarefas 2 a 5 |
| `link_so_alcanca_a_propria_proposta` | Duas empresas e duas propostas em uma delas. Com o hash de uma: lê 1 linha em `proposals` e **zero** em `tenants`, `customers`, `budgets`, `budget_items`, `proposal_events`, `tenant_memberships` e `audit_logs` |
| `link_trocado_cancelado_ou_inventado_nao_le_nada` | Os três: zero linhas |
| `link_vencido_le_e_nao_responde` | Inserida já vencida: lê a linha; `UPDATE` de visualização e de resposta mudam zero linhas |
| `link_so_responde` | Pelo link, falham: mudar título, total, documento, `valid_until`, `link_hash` e `sent_by`; cancelar; aprovar sem nome; excluir (`42501`); inserir proposta (`42501`) |
| `link_so_registra_o_que_aconteceu` | Evento `approved` com a proposta ainda enviada, `viewed` sem data de visualização, `sent`, `canceled`, com `actor_user_id` ou de outra proposta: todos `42501`. Depois de aprovar, o evento `approved` entra uma vez; a segunda falha com `23505` |
| `empresa_nao_assina_pelo_cliente` | No contexto da empresa: `decision_name` preenchido, visualização alterada, evento sem pessoa e evento `viewed` falham |
| `proposta_enviada_nao_muda` | Como `app_user` **e** como dona das tabelas: cada coluna de conteúdo (`title`, `intro`, `terms`, `valid_until`, `document`, `total`, `sent_at`, `version`, `budget_id`, `revision`) falha, e excluir também |
| `estados_finais_sao_finais` | Cada par das 5 situações enviadas: só passam enviada → aprovada, recusada, cancelada (no prazo) e enviada → vencida (fora dele). Depois de encerrada, `closed_at`, nome, motivo e visualizações não mudam |
| `trocar_link_so_quando_ele_abre_o_documento` | Passa em enviada no prazo, aprovada e recusada. Falha em vencida, gravada ou só pela data |
| `um_rascunho_e_uma_viva_por_orcamento` | Dois rascunhos, duas enviadas, e enviada com aprovada falham com `23505`. Recusada e enviada convivem |
| `banco_confere_a_proposta` | `23514`: enviada sem documento, sem validade ou sem link; cancelada com link; aprovada sem `closed_at`; nome numa enviada; versões 0 e 21 |
| `proposta_so_aponta_para_a_propria_empresa` | Orçamento de outra empresa e evento de proposta alheia: `23503` |
| `proposta_nasce_rascunho` | `INSERT` com `status`, `document` ou `link_hash` falha com `42501` |
| `eventos_so_crescem` | `UPDATE`, `DELETE` e `TRUNCATE` falham até para a dona. Excluir um **rascunho** funciona |
| `excluir_a_conta_nao_apaga_a_proposta` | Quem criou e enviou é excluído: a proposta fica, sem autor, com documento e link iguais |
| `dia_de_sao_paulo` | `app_day_end('2027-01-31')` é `2027-02-01T02:59:59.999999Z`. A situação de uma enviada com validade hoje é `sent`, ontem é `expired`, com ou sem visualização. `app_today()` bate com `now()` menos 3 h |
| `token_do_link_se_refaz` | A mesma chave e o mesmo `link_id` dão o mesmo token; mudar um dos dois muda tudo; `Token::parse` aceita o resultado; valor fixo conferido com outra ferramenta |
| Configuração | Produção sem `SHARE_LINK_KEY` ou com 31 caracteres não inicia. Em desenvolvimento, inicia. O valor não aparece no `Debug` |
| `visitante_com_cookie_estranho` | Cookie inventado, vencido ou malformado: segue como ninguém, e não como 401 |

Os mínimos de `access.rs`: Tarefa 2, 2 rotas; Tarefa 3, 5; Tarefa 4, 5 (`send`, `GET link`, `POST link`, `answer`, `cancel`); Tarefa 5, 3 públicas. Total: 12 de empresa + 3.

- [ ] **Step 2:** `api.ps1 migrate`, antes de escrever as consultas.
- [ ] **Step 3: Rodar e ver falhar** (compilação 1), com os testes das Tarefas 1 a 6 já escritos.
- [ ] **Step 4: Implementar. Step 5: Rodar e ver passar** com as Tarefas 2 a 6. Provar em `app_test`, numa transação desfeita, que `down` e `up` rodam em sequência.
- [ ] **Step 6: Commit** `feat(db): propostas, eventos e contexto do link`

---

### Task 2: Dados da empresa

**Files:**
- Create: `apps/api/src/modules/tenants/profile.rs`
- Modify: `modules/tenants/{mod.rs,routes.rs}`, `openapi.rs`
- Test: `apps/api/tests/api/tenant_profile.rs`

**Interfaces:**
- Produces:
  - `GET /v1/t/{slug}/profile` (`Member`) → 200 `TenantProfile`
  - `PUT /v1/t/{slug}/profile` (`TenantUpdate`) → 200 `TenantProfile`. Corpo e resposta têm o mesmo formato. Todo campo é obrigatório no JSON e aceita `null`:

```json
{ "legal_name": "Ateliê Lume Ltda", "document": "12345678000195", "email": "contato@lume.example",
  "phone": "(11) 98765-4321",
  "address": { "postal_code": "01310100", "street": "Rua das Flores", "number": "10",
               "complement": null, "district": "Centro", "city": "São Paulo", "state": "SP" },
  "proposal_terms": "Pagamento em 2 vezes.\nPrazo de 30 dias." }
```

  - `address` usa `shared::address::Address`, com os nomes de campo que ele já tem
  - `tenants::profile::read(&mut TenantTx) -> Result<TenantProfile, AppError>`, usado pela proposta

**Regras:** valida como o cadastro de clientes. O documento é CPF ou CNPJ pelo tamanho, com os dígitos conferidos. Sem `revision`: vale a última gravação (seção 9.3). Auditoria `tenant.profile_updated` com `{"fields": [...]}`, sem valores. Sem diferença, nada é gravado nem auditado. O **nome** da empresa continua na rota que já existe.

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `perfil_comeca_vazio` | Empresa nova: seis campos `null` |
| `salva_e_le_de_volta` | Documento com pontuação volta só com letras e números; quebras de linha das condições ficam; auditoria com os nomes dos campos e nenhum valor |
| `cpf_ou_cnpj` | `529.982.247-25`, `12.345.678/0001-95` e um CNPJ com letras valem; dígito errado, 12 algarismos e `111.111.111-11` dão `document` inválido |
| `campo_esquecido_e_recusado` | Sem `phone` no JSON: 422. Com `null`: apaga |
| `tamanhos` | Condições com 10.000 passam e com 10.001 não; razão social 120 e 121 |
| `so_quem_pode_muda` | Vendas e Leitura leem (200) e não gravam (403) |
| `perfil_e_auditoria_andam_juntos` | Com a auditoria quebrada, 500 e nada muda |
| `mudar_o_perfil_nao_mexe_em_proposta_enviada` | O documento de uma enviada continua com os dados antigos; o de um rascunho mostra os novos |

- [ ] **Step 2: Implementar. Step 3: Ver passar** `tenant_profile::`.
- [ ] **Step 4: Commit** `feat(api): dados da empresa para as propostas`

---

### Task 3: Rascunhos, lista e o documento

**Files:**
- Create: `apps/api/src/modules/proposals/{mod.rs,routes.rs,service.rs,repo.rs,dto.rs,document.rs}`
- Modify: `modules/mod.rs`, `openapi.rs`, `shared/{error.rs,money.rs}`, `modules/budgets/{calc.rs,dto.rs}` (ler de volta valores congelados)
- Test: `apps/api/tests/api/proposals.rs`, e dentro de `document.rs`

**Interfaces:**
- Produces:

| Rota | Acesso | Resposta |
|---|---|---|
| `POST /v1/t/{slug}/budgets/{id}/proposals`, sem corpo | `ProposalsWrite` | 201 `ProposalDetails` · 404 · 409 `draft-exists`, `already-approved`, `proposal-limit`, `budget-archived` |
| `GET …/proposals?q&state&page` | `Member` | `Page<ProposalSummary>` |
| `GET …/proposals/{id}` | `Member` | `ProposalDetails` |
| `PUT …/proposals/{id}` `{ "revision", "proposal": { "title", "intro", "terms", "valid_until" } }` | `ProposalsWrite` | 200 `ProposalDetails` · 409 `stale`, `not-draft`, `already-approved` · 422 |
| `DELETE …/proposals/{id}` | `ProposalsWrite` | 204 · 409 `not-draft` |

```rust
pub enum ProposalState { Draft, Sent, Viewed, Approved, Rejected, Expired, Canceled }  // minúsculas no JSON
pub enum Decision { Approved, Rejected }

/// O que aparece na folha. É também o que o cliente recebe.
pub struct ProposalDocument {
    pub format: u8, pub number: i32, pub version: i16,
    pub title: String, pub intro: Option<String>, pub terms: Option<String>,
    pub sent_on: Option<Date>, pub valid_until: Option<Date>,
    pub company: DocumentCompany, pub customer: DocumentCustomer, pub items: Vec<DocumentItem>,
    pub subtotal: Money, pub discount: Option<Discount>, pub discount_total: Money, pub total: Money,
}
/// O que fica gravado: a folha e o que só a empresa vê.
pub struct StoredDocument { #[serde(flatten)] pub shown: ProposalDocument, pub source: Source }
pub struct Source {
    pub title: String, pub notes: Option<String>, pub valid_until: Option<Date>,
    /// Na ordem dos itens.
    pub catalog_item_ids: Vec<Option<Uuid>>,
}
```

  - `document::build(proposal, budget: &BudgetRow, customer, profile) -> StoredDocument`: função pura, usada pela prévia do rascunho e pelo envio. **A mesma função**, para a prévia e o congelado nunca divergirem
  - `StoredDocument::parse(&str) -> Result<StoredDocument, AppError>`: recusa `format` desconhecido com erro interno, sem copiar o conteúdo para o log
  - `ProposalDetails`:

```json
{ "id": "…", "budget_id": "…", "number": 12, "version": 2, "state": "draft",
  "customer": { "id": "…", "name": "Ótica Central", "archived": false },
  "title": "Reforma da loja", "intro": null, "terms": "Pagamento em 2 vezes.",
  "valid_until": "2027-01-31", "revision": 3, "budget_revision": 7, "budget_archived": false,
  "document": { "format": 1, "number": 12, "version": 2, "title": "Reforma da loja",
    "intro": null, "terms": "Pagamento em 2 vezes.", "sent_on": null, "valid_until": "2027-01-31",
    "company": { "name": "Ateliê Lume", "legal_name": null, "document": "CNPJ 12.345.678/0001-95",
                 "email": null, "phone": null, "address": ["Rua das Flores, 10", "Centro, São Paulo - SP, 01310-100"] },
    "customer": { "name": "Ótica Central", "document": null },
    "items": [ { "name": "Instalação", "description": null, "unit": "hora", "quantity": "1.5",
                 "unit_price": "33.33", "discount": { "kind": "percent", "value": "10.00" }, "total": "45.00" } ],
    "subtotal": "45.00", "discount": null, "discount_total": "0.00", "total": "45.00" },
  "live": { "version": 1, "state": "viewed" },
  "sent_at": null, "first_viewed_at": null, "last_viewed_at": null, "closed_at": null,
  "answer": null, "events": [], "created_at": "…" }
```

  - `live`: a **outra** proposta enviada (no prazo) ou aprovada do mesmo orçamento, ou `null`. É o que a tela usa para avisar o que vai ser substituído
  - `answer`: `{ "decision", "by_client", "name", "note", "at" }`. `name` é o que o cliente digitou ou, se a empresa registrou, o nome da pessoa da empresa (`null` se a conta não existe mais)
  - `events`: `{ "type", "by", "at" }`, os 100 mais novos, do mais novo para o mais antigo. `by` é o nome de quem é da empresa, ou `null` para o cliente. Uma vencida ganha um evento calculado, `expired`, na data em que venceu. **Nunca** traz IP, navegador ou link
  - `ProposalSummary { id, budget_id, number, version, title, customer, state, total, valid_until, sent_at, created_at, budget_archived }`. Num rascunho, `total` é o do orçamento agora
  - `state` na consulta: um dos sete, ou `open`. Outro valor: 422. Não há `archived`: propostas de orçamentos arquivados aparecem, com a marca

**Regras do documento**

1. Documento da **empresa** por extenso, com o tipo na frente: `CNPJ 12.345.678/0001-95` ou `CPF 529.982.247-25`.
2. Do **cliente**, só nome e documento. CNPJ inteiro; CPF **já mascarado ao montar**: `CPF ***.982.247-**`. O número inteiro não entra nem em `source`.
3. O endereço da empresa vira até duas linhas de texto, sem as partes vazias.
4. Datas são dias, sem hora. `sent_on` é `app_today()` no envio.

**Regras do rascunho**

1. Prende o orçamento, confere arquivado, aprovada, rascunho aberto e limite, nesta ordem. Versão: a maior que existe mais um. O número de um rascunho excluído é usado de novo, porque ninguém de fora o viu.
2. **Versão 1:** título do orçamento, apresentação vazia, condições padrão da empresa. **Seguintes:** título, apresentação e condições da versão anterior.
3. **Validade:** a do orçamento, se for hoje ou depois; senão, vazia. Vale para todas as versões.
4. O rascunho pode ser salvo incompleto, sem validade ou com data passada. Só o envio exige.
5. Depois de uma aprovação, um rascunho esquecido só pode ser excluído.
6. Auditoria: `proposal.created` e `proposal.deleted` com `{"number": 12, "version": 2}`; `proposal.updated` com `{"fields": ["terms"]}`. Entidade `("proposal", id)`. Sem textos nem nomes.
7. Lista da mais nova para a mais antiga (`id DESC`, que cresce com o tempo). Busca `12`, `#12` e `nº 12` trazem primeiro as do orçamento 12.

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `cria_rascunho_do_orcamento` | Versão 1, `draft`, textos e validade das regras; `document` já traz itens e totais do orçamento; auditoria só com número e versão |
| `validade_sugerida` | Orçamento com hoje e com daqui a 30 dias: copia. Ontem e vazia: `null` |
| `corrigir_o_orcamento_corrige_o_rascunho` | O orçamento passa de 45,00 para 74,03: `GET` do rascunho traz 74,03 e `budget_revision` nova |
| `versao_seguinte_parte_da_anterior` | Depois de uma recusada com condições próprias, a versão 2 traz os textos dela, e não o padrão da empresa |
| `um_rascunho_por_orcamento` | O segundo dá 409 com o `id` do primeiro. Dois ao mesmo tempo, com o orçamento preso: 201 e 409, nunca 500 |
| `sem_rascunho_depois_de_aprovada` | 409 `already-approved` ao criar e ao editar; excluir o rascunho esquecido dá 204 |
| `limite_de_versoes` | Com 19 canceladas inseridas, a 20ª dá 201; com 20, 409 `proposal-limit` |
| `orcamento_arquivado_nao_tem_proposta_nova` | 409 `budget-archived` |
| `editar_e_revisao` | Salva os 4 campos; `revision` antiga dá `stale` sem mudar nada; salvar igual não sobe a revisão nem audita |
| `rascunho_incompleto_pode_ser_salvo` | Validade `null` e `2020-01-01` passam; `2027-02-29` dá `invalid_date` |
| `so_rascunho_se_exclui` | Rascunho: 204. Enviada, recusada, cancelada e vencida: 409 `not-draft` |
| `documento_mostra_so_o_necessario` | Endereço, e-mail, telefone, observações e **o CPF inteiro** do cliente não aparecem em lugar nenhum do JSON, nem do gravado. Com CNPJ, aparece inteiro |
| `documento_congelado_volta_igual` | Montar, gravar, ler e montar de novo dá o mesmo, com 200 itens, emojis e os maiores valores |
| `lista_busca_e_situacao` | Uma de cada situação: cada filtro traz só a sua; `open` traz enviada e vista; `x` dá 422. Acha por número, título do orçamento, nome e CPF do cliente. Vencida pela data aparece em `expired`, e não em `sent` |
| `proposta_de_outra_empresa_nao_existe` | As 9 rotas com `{id}` alheio dão 404, inclusive as da Tarefa 4 |
| `leitura_ve_sem_link` | `GET` dão 200; nenhuma resposta tem `url`, `link`, `token` nem 64 letras hexadecimais seguidas; as rotas de escrita dão 403 |
| `proposta_e_auditoria_andam_juntas` | Com a auditoria quebrada, criar, editar e excluir dão 500 e nada muda |

- [ ] **Step 2: Implementar.** O SQLx do projeto não tem o recurso `json`: o documento entra com `$n::text::jsonb` e sai com `document::text`. Ligar o recurso recompilaria as bibliotecas grandes. **Step 3: Ver passar** `proposals::` e `document`.
- [ ] **Step 4: Commit** `feat(api): rascunhos e lista de propostas`

---

### Task 4: Enviar, link, cancelar e registrar resposta

**Files:**
- Modify: `modules/proposals/{routes.rs,service.rs,repo.rs,dto.rs}`
- Test: `apps/api/tests/api/proposal_changes.rs`

**Interfaces:**
- Produces, todas com `ProposalsWrite`:

| Rota | Resposta |
|---|---|
| `POST …/proposals/{id}/send` `{ "revision": 3, "budget_revision": 7 }` | 200 `{ "url": "https://…/p/<token>" }` · 409 `stale`, `not-draft`, `already-approved`, `budget-archived` · 422 |
| `GET …/proposals/{id}/link` | 200 `{ "url" }` · 409 `proposal-closed`, `link-key-changed` |
| `POST …/proposals/{id}/link` | 200 `{ "url" }` novo · 409 `proposal-closed` |
| `POST …/proposals/{id}/answer` `{ "decision": "approved", "note": null }` | 204 · 409 `proposal-closed` |
| `POST …/proposals/{id}/cancel` | 204 · 409 `proposal-closed` |

`url` é `{app_origin}/p/{token}`. As respostas levam `Cache-Control: no-store`, que a API já põe em tudo.

**Regras do envio**, numa transação:

1. Lê o `budget_id` da proposta, prende o orçamento e depois todas as propostas dele, por versão.
2. Confere, nesta ordem: existe (404); é rascunho (`not-draft`); nenhuma aprovada (`already-approved`); as duas revisões (`stale`); orçamento não arquivado; pelo menos um item; validade entre `app_today()` e um ano depois. Os erros de campo saem juntos.
3. Se há uma enviada: no prazo, vira `canceled`, perde o link e ganha o evento `superseded`; vencida pela data, vira `expired` com `closed_at = app_day_end(valid_until)` e mantém o link.
4. Monta o documento com `document::build`, sorteia o `link_id` (16 bytes de `getrandom`), deriva o token e grava: `status`, `document`, `total`, `link_id`, `link_hash`, `sent_by`, `sent_at`, `revision + 1`.
5. Evento `sent`; auditoria `proposal.sent` com `{"number": 12, "version": 2, "total": "74.03", "replaced": 1}` (`replaced` só se houve).

**Copiar o link:** refaz o token de `link_id` e compara o hash com o gravado. Diferente: `link-key-changed`. Vale em enviada no prazo, aprovada e recusada.
**Trocar:** `link_id` e hash novos, evento `link_replaced`, auditoria `proposal.link_replaced`. Vale nas mesmas situações.
**Cancelar:** só enviada no prazo. Apaga o link, grava `closed_at`, evento e auditoria `proposal.canceled`.
**Registrar resposta:** só enviada no prazo. `decision_name` fica vazio, `decision_note` guarda a observação, o evento leva a pessoa, e a auditoria `proposal.answered` leva `{"decision": "approved"}`. Não manda e-mail.

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `enviar_congela_tudo` | Depois do envio, mudar orçamento, cliente (nome e CNPJ) e perfil da empresa não muda um byte do `document` |
| `enviar_confere_as_duas_revisoes` | Orçamento salvo por outra pessoa no meio: `stale`, nada enviado, a versão anterior segue valendo. O mesmo com o rascunho. Com as revisões novas, 200 |
| `o_que_falta_para_enviar` | Sem itens e sem validade: `items` e `valid_until` `required` **juntos**. Ontem: `past`. Hoje e hoje + 1 ano passam; um dia a mais: `too_far` |
| `total_zero_pode_ser_enviado` | Item de cortesia: 200 |
| `versao_nova_encerra_a_anterior` | v1 enviada → `canceled` com `superseded`; o link dela dá 404. v1 vencida pela data → `expired`, `closed_at` no último microssegundo do dia, e o link dela ainda diz que venceu |
| `recusada_nao_impede_versao_nova` | v1 recusada fica recusada; v2 sai |
| `aprovada_impede_o_envio` | 409 `already-approved`; o rascunho continua rascunho |
| `link_copiado_e_o_mesmo` | `GET link` duas vezes e depois de reiniciar com a mesma chave: igual ao do envio, byte a byte, e abre a proposta |
| `chave_trocada` | Com outra `share_link_key`: o link antigo **abre**; `GET link` dá `link-key-changed`; trocar resolve |
| `trocar_o_link` | O antigo dá 404, o novo abre, o conteúdo e a `revision` são iguais. Vale em aprovada e recusada; não em vencida, cancelada e rascunho |
| `cancelar` | Link 404, evento e auditoria. Repetir: `proposal-closed`. Vencida pela data: idem |
| `empresa_registra_a_resposta` | Aprovada e recusada, com e sem observação; `answer.by_client` falso, com o nome de quem registrou; nenhum e-mail. Vencida: `proposal-closed` |
| `leitura_nao_recebe_link` | As cinco rotas: 403, e o 403 não traz o link |
| `envio_e_auditoria_andam_juntos` | Com a auditoria quebrada, cada ação dá 500 e nada muda: situação, link, eventos, versão anterior |
| `dois_envios_ao_mesmo_tempo` | Com o orçamento preso: 200 e 409 `not-draft`; um só evento `sent` |
| `editar_o_orcamento_enquanto_envia` | Nas duas ordens da [tabela de corridas](#corridas-e-ordem-das-travas) |
| `orcamento_arquivado_nao_envia` | 409 `budget-archived` |

- [ ] **Step 2: Implementar. Step 3: Ver passar** `proposal_changes::`.
- [ ] **Step 4: Commit** `feat(api): envio, link e encerramento de propostas`

---

### Task 5: O link do cliente

**Files:**
- Create: `apps/api/src/modules/proposals/public.rs`
- Modify: `modules/proposals/{routes.rs,dto.rs}`, `shared/mail/templates.rs`, `openapi.rs`
- Test: `apps/api/tests/api/proposal_link.rs`, `apps/api/tests/logs.rs`

**Interfaces:**
- Produces, com `x-access` `public` e o extrator `Visitor`:

| Rota | Resposta |
|---|---|
| `POST /v1/public/proposals/open` `{ "token" }` | 200 `PublicProposal` · 404 `invalid-link` |
| `POST /v1/public/proposals/viewed` `{ "token" }` | 204, mesmo sem efeito · 404 `invalid-link` |
| `POST /v1/public/proposals/answer` `{ "token", "decision", "name", "note" }` | 200 `PublicProposal` já respondida · 403 `member-view` · 404 · 409 `already-answered`, `proposal-expired` · 422 · 429 |

```json
{ "state": "sent", "company": "Ateliê Lume", "number": 12, "valid_until": "2027-01-31",
  "document": { "…": "ProposalDocument" }, "answer": null, "viewing_as_member": false }
```

- `state`: `sent`, `approved`, `rejected` ou `expired`. `viewed` vira `sent`: o cliente não precisa saber que é observado.
- `answer`: `{ "decision", "by_client", "name", "at" }`. O motivo **não** volta. Registrada pela empresa: `by_client` falso e `name` com o **nome da empresa**, nunca o da pessoa.
- Vencida: `document` e `answer` são `null`, e não há versão, título, total nem cliente.
- A resposta é montada campo a campo de `ProposalDocument`. `source` não faz parte do tipo público, então esquecê-la não compila.

**Regras**

1. Token malformado, trocado, cancelado, substituído ou inventado: o mesmo 404, com o mesmo corpo e os mesmos headers. Token malformado **não** vira 422.
2. Quem é da empresa: `Visitor.user_id` → `UserTx::belongs_to(tenant_id)`, em outra transação, só para ler. `viewed` responde 204 sem gravar; `answer`, 403.
3. Ordem em `answer`: validar o corpo, abrir o link (404), membro (403), limite por link, gravar. O limite conta pelo hash, e só depois de o link existir: inventar tokens gasta só o limite do IP. O `TOKEN_IP`, de 30 em 15 min, **não** é usado: clientes atrás da mesma rede se bloqueariam.
4. `ProposalLinkTx::answer` devolveu `false`: abre de novo para dizer por quê, 404, `already-answered` ou `proposal-expired`.
5. **E-mail**, depois de confirmar a transação, por `Background::spawn`: abre `UserTx(sent_by)`, confere que ainda participa e lê o `slug` e o e-mail da conta. Sem `sent_by` ou fora da empresa: nenhum. Uma falha aqui não muda a resposta ao cliente.

| Parte do e-mail | Texto |
|---|---|
| Assunto, fixo | "Sua proposta foi aprovada" · "Sua proposta foi recusada" |
| Corpo | "A proposta 12 foi aprovada pelo link." · "A proposta 12 foi recusada pelo link." |
| Botão | "Ver proposta" → `{origin}/t/{slug}/propostas/{id}` |
| Fim | "Você recebeu este aviso porque enviou a proposta." |

`mail::templates::proposal_answered(origin, slug, id, number: i32, decision)`: sem nenhum parâmetro de texto que venha do cliente. Nome e motivo ficam na proposta.

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `cliente_abre_a_proposta` | Sem sessão: documento igual ao congelado, `state` `sent` antes e depois de vista |
| `todo_link_que_nao_vale_responde_igual` | `Reply::fingerprint()` idêntico em `open`, `viewed` e `answer` para: trocado, cancelado, substituído, inventado, vazio, com 63 letras, em maiúsculas e o token de um convite |
| `vencida_nao_entrega_nada` | Inserida já vencida: só `state`, `company`, `number` e `valid_until`. O corpo inteiro não contém total, título, item, cliente nem "versão" |
| `resposta_publica_nao_vaza` | Com CPF, endereço, e-mail e telefone no cadastro, observações no orçamento e motivo de recusa: nenhum aparece em `open` nem em `answer`. Também não: identificadores, `source`, `revision`, nome de quem enviou |
| `aprovar_pelo_link` | 200 com nome e data; orçamento e proposta `approved`; evento sem pessoa, com IP protegido e navegador; auditoria **sem** linha nova |
| `recusar_com_motivo` | O motivo aparece para a empresa e não na resposta pública. `approved` com `note`: `not_allowed` |
| `aprovar_duas_vezes` | Em sequência: 200 e 409. Ao mesmo tempo, com a linha presa: 200 e 409, um evento e um e-mail. O nome gravado é o do primeiro |
| `aprovar_enquanto_sai_versao_nova` | Com a linha da v1 presa, nas duas ordens da tabela de corridas. Nunca as duas aprovadas ou enviadas, nunca 500 |
| `aprovar_enquanto_o_link_e_trocado` | Resposta 404 e proposta ainda enviada, com o link novo |
| `vencida_nao_aceita_resposta` | 409 `proposal-expired`, nada gravado |
| `ultimo_dia_vale` | Validade `app_today()`: 200 |
| `visualizacao` | A primeira grava data e evento; a segunda, só a última data. `revision` igual. Duas primeiras juntas: um evento |
| `abrir_nao_conta_como_visualizacao` | 5 chamadas a `open`: nada muda |
| `membro_ve_como_o_cliente` | Cada uma das 4 funções: `viewing_as_member` verdadeiro, `viewed` 204 sem efeito, `answer` 403. Membro de **outra** empresa e quem já saiu desta: tratados como cliente |
| `cookie_ruim_nao_atrapalha_o_cliente` | Cookie vencido ou inventado: abre e aprova |
| `limites` | A 11ª resposta em 15 min no mesmo link: 429 com `Retry-After`; outro link do mesmo IP segue. Inventar tokens não gasta o limite de nenhum link. A 121ª abertura do IP em 1 min: 429 |
| `aviso_por_email` | Para quem enviou, com assunto fixo, número e resultado. Com nome `Maria <b>` e motivo com um endereço: o e-mail não contém nenhum dos dois. Quem enviou saiu da empresa ou teve a conta excluída: nenhum e-mail, e a resposta vale |
| `outra_origem_nao_responde` | `answer` com `Origin` de outro site: recusado, como nas outras rotas |
| `logs_nao_contem_segredos` | Ganha o ciclo inteiro: enviar, copiar, trocar, abrir, ver, aprovar e recusar. Nenhum log em `TRACE` traz os tokens, os hashes, os endereços `/p/…`, a chave, o nome de quem respondeu nem o motivo |
| `token_so_onde_deve` | Depois do ciclo, o token e o hash não estão em `audit_logs` nem em `proposal_events`, e o token não está em nenhuma coluna de `proposals` |

- [ ] **Step 2: Implementar. Step 3: Ver passar** `proposal_link::` e `logs`.
- [ ] **Step 4: Commit** `feat(api): proposta pelo link do cliente`

---

### Task 6: O orçamento conhece as propostas

**Files:**
- Modify: `modules/budgets/{service.rs,repo.rs,dto.rs,routes.rs}`, `docs/api/openapi.json`, `apps/web/src/lib/api/schema.d.ts`
- Test: `apps/api/tests/api/budget_proposals.rs`

**O que muda no bloco 2**

| Onde | Hoje | Passa a ser |
|---|---|---|
| `BudgetSummary` | — | Ganha `state`: `none`, `draft`, `sent`, `viewed`, `approved`, `rejected`, `expired`, `canceled` |
| `total` na lista | O do orçamento | Se aprovado, o da proposta aprovada. O título continua o do orçamento, que é o que a busca lê |
| `GET /budgets` | — | Ganha `?state=`, com os oito valores e `open` |
| `BudgetDetails` | — | Ganha `state`, `locked` (há aprovada), `customer_locked` (alguma já foi enviada) e `proposals: [{ id, version, state, total, sent_at, closed_at }]`, da mais nova para a mais antiga |
| `GET /budgets/{id}` aprovado | O orçamento | Título, observações, validade, itens, descontos e totais vêm do **documento aprovado**. Cliente, número, datas e arquivamento, do orçamento |
| `PUT /budgets/{id}` | 200, 409 `stale` | Aprovado: 409 `already-approved`, antes de olhar a revisão. Outro cliente depois do primeiro envio: 422 `customer_id` `locked` |
| `POST …/duplicate` | Copia o orçamento | Aprovado: copia do documento. Item que saiu do catálogo vira avulso (`catalog_item_id` nulo) |
| `POST …/archive` | 204 | 409 `proposal-sent` se houver uma enviada no prazo. Com rascunho, aprovada, recusada, vencida ou cancelada, 204 |
| `DELETE /budgets/{id}` | 204 | 409 `has-proposals` com qualquer proposta, até rascunho. `proposals_budget_fk` como rede |

**Situação, na primeira que valer** (seção 4.3): aprovada → enviada ou vista → rascunho → a encerrada de maior versão → nenhuma. Uma enviada com a data passada é **encerrada**: com um rascunho aberto, mostra Rascunho. A **página** usa `LATERAL … ORDER BY <ordem>, version DESC LIMIT 1`, que levou 2 ms no ensaio. A **contagem com filtro** agrupa as propostas por orçamento e lê `app_today()` uma vez só, fora da linha: 75 ms, contra 252 ms com `LATERAL`. Para chegar aos 50 ms, medir na Tarefa 1 um índice `(tenant_id, budget_id) INCLUDE (status, version, valid_until, first_viewed_at)`. Um teste confere que página e contagem concordam em cada situação da tabela, porque a regra fica escrita duas vezes.

- [ ] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `situacao_na_primeira_que_valer` | Tabela: nada → `none`; rascunho → `draft`; enviada → `sent`; vista → `viewed`; vista + rascunho → `viewed`; vencida pela data + rascunho → `draft`; recusada → `rejected`; recusada v1 + cancelada v2 → `canceled`; vencida v1 + recusada v2 → `rejected`; aprovada v2 + rascunho → `approved` |
| `filtro_por_situacao` | Cada linha acima só aparece no filtro certo; `open` traz as duas em aberto. Junto com busca, cliente e arquivados. Contagem igual à lista |
| `aprovado_mostra_o_que_foi_aprovado` | Envia com 45,00, muda o orçamento para 74,03, o cliente aprova. Lista e lista do cliente: 45,00. Página: itens, título, observações e total do envio |
| `aprovado_nao_se_edita` | `PUT` dá `already-approved`, e a linha do orçamento fica como estava |
| `duplicar_parte_do_aprovado` | No mesmo caso, a cópia tem 45,00, os itens do envio, validade vazia e as ligações com o catálogo; um item excluído do catálogo vira avulso |
| `sem_aprovacao_duplica_o_atual` | Enviada e não aprovada: a cópia tem 74,03 |
| `cliente_fica_preso_no_primeiro_envio` | Só rascunho: troca passa, e o rascunho mostra o cliente novo. Enviada, recusada ou cancelada: `locked`. Salvar com o mesmo cliente passa |
| `arquivar_com_proposta` | As sete situações, conforme a tabela |
| `excluir_com_proposta` | As sete: 409. Excluído o único rascunho, 204 |
| `excluir_enquanto_nasce_a_proposta` | Criação presa antes de confirmar: a exclusão espera e dá 409, nunca 500 |
| `aprovacao_no_meio_de_uma_edicao` | Edição presa entre a conferência e a gravação, aprovação confirmada: os dois dão 200, e a página mostra o aprovado |
| Testes do bloco 2 | Continuam passando sem mudança, fora os campos novos |

- [ ] **Step 2: Implementar. Step 3: Rodar e ver passar** a suíte completa da API e `api.ps1 check`.
- [ ] **Step 4: Gerar o contrato:** `api.ps1 prepare`, `api.ps1 openapi` e `npx --yes pnpm@12.30.1 --filter web run api:types`.
- [ ] **Step 5: Commit** `feat(api): situação e trava do orçamento pela proposta`

---

### Task 7: Peças das telas e dados da empresa

**Files:**
- Create: `apps/web/src/lib/features/proposals/{ProposalDocument.svelte,ProposalTable.svelte,proposal.ts,proposal.fixture.ts}`, `lib/schemas/{proposal.ts,profile.ts}`
- Modify: `lib/features/proposals/status.ts`, `lib/components/ui/status-pill/StatusPill.svelte`, `lib/features/tenants/{nav.ts,roles.ts}`, `lib/features/records/{ListFilters.svelte,list-query.ts,ArchiveActions.svelte}`, `lib/api/problem.ts` (e a cópia em `lib/server/api/problem.ts`, se ainda existir), `routes/(app)/t/[slug=slug]/configuracoes/{+page.server.ts,+page.svelte}`, `routes/dev/ui/sections/*`
- Test: um `*.spec.ts` por peça

**Interfaces:**
- Produces:
  - `ProposalDocument { document, banner? }`: a folha. Só HTML e CSS, sem `bits-ui`: a página do cliente a carrega. Fica dentro de `data-theme="light"`, então é clara mesmo com o site escuro
  - `PROPOSAL_STATUS_LABEL`: Rascunho, Enviada, Visualizada, Aprovada, **Recusada**, **Vencida**, **Cancelada**
  - `describeProposalEvent(event)`, `describeAnswer(answer)`: textos da tabela abaixo
  - `ListFilters` aceita `states` (parâmetro `situacao` no endereço) e pode esconder "Ativos/Arquivados"
  - `ArchiveActions` troca `inUse` por `blocked?: string`, a razão de não poder excluir
  - `proposalSchema`, `toProposalBody`; `profileSchema`, `toProfileBody`
  - Menu: **Propostas** entre Orçamentos e Membros, para todas as funções
  - Dica de Vendas: "Cuida dos clientes, dos orçamentos e das propostas, e usa o catálogo, sem mudar os preços dele. Não vê a lista de membros."
  - Configurações com dois formulários: o nome (`?/nome`) e os dados da empresa (`?/dados`, botão "Salvar dados")

| Situação | Texto |
|---|---|
| Evento `sent` | "Ana Lima enviou a proposta." |
| `link_replaced` | "Ana Lima trocou o link." |
| `viewed` | "O cliente abriu a proposta pela primeira vez." |
| `approved` · `rejected`, pelo cliente | "Aprovada pelo link por Maria Souza." · "Recusada pelo link por Maria Souza." |
| `approved` · `rejected`, pela empresa | "Ana Lima registrou a aprovação." · "Ana Lima registrou a recusa." |
| `canceled` · `superseded` · `expired` | "Ana Lima cancelou a proposta." · "Ana Lima enviou uma versão nova no lugar desta." · "A proposta venceu." |
| Sem o nome de quem fez | "Alguém que saiu", como no histórico do orçamento |
| Aviso ao lado do CPF ou CNPJ da empresa | "Aparece nas suas propostas, inclusive se for um CPF." |
| Condições padrão | "Entram em toda proposta nova, e você pode mudar em cada uma. As que já foram enviadas não mudam." |

- [ ] **Step 1: Testes que falham**

| Peça | Verificação |
|---|---|
| `ProposalDocument` | Nome da empresa no topo, "Proposta 12", "Versão 2" só a partir da segunda, itens em tabela que vira lista a 375 px, descontos só se houver, total em destaque, "Válida até 31/01/2027". Texto com `<b>` e quebras de linha sai como foi digitado. 200 itens, 120 letras sem espaço e o maior valor sem rolagem horizontal. Sem empresa preenchida, sem linhas vazias |
| `describeAnswer` | Registrada pela empresa: "Resposta registrada por Ana Lima em 25/12/2026 14:30. O cliente não respondeu pelo link." |
| `StatusPill` | Sete situações, com contraste nos dois temas |
| `ListFilters`, `readListQuery` | `situacao=x` é ignorada; mudar o filtro volta à primeira página; "Limpar" tira a situação |
| `problem` | Todos os `type` do contrato têm texto próprio |
| Configurações | Um formulário com erro não mexe no outro. Sem JavaScript, os dois funcionam. CNPJ inválido avisa no campo |
| `tenantNav`, `ROLE_HINT` | Ordem e textos |
| `ArchiveActions` | Cliente e item do catálogo continuam com o texto do bloco 2 |

- [ ] **Step 2: Rodar e ver falhar. Step 3: Implementar. Step 4: Ver passar,** com `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): documento da proposta e dados da empresa`

---

### Task 8: Propostas na empresa

**Files:**
- Create: `routes/(app)/t/[slug=slug]/propostas/{+page.server.ts,+page.svelte}`, `propostas/[id=uuid]/{+page.server.ts,+page.svelte}`, `lib/features/proposals/{DraftForm.svelte,SendProposal.svelte,LinkPanel.svelte,AnswerForm.svelte,ProposalTimeline.svelte,BudgetProposals.svelte}`
- Modify: `orcamentos/{+page.server.ts,+page.svelte}`, `orcamentos/[id=uuid]/{+page.server.ts,+page.svelte}`, `lib/features/budgets/{BudgetTable.svelte,BudgetEditor.svelte}`, `clientes/[id=uuid]/+page.svelte`, `scripts/report-bundle.ts`
- Test: um `*.spec.ts` por página e componente

**Interfaces:**
- Consumes: Tarefas 3, 4, 6 e 7
- Produces: `/propostas?busca&situacao&pagina`; `/propostas/[id]` com as actions `salvar`, `enviar`, `excluir`, `trocar-link`, `cancelar` e `responder`; `/orcamentos/[id]` com a action `proposta`

**Comportamento**

- **Rascunho:** o formulário em cima e a folha embaixo, como o cliente vai ver. "Gerar link" fica desativado com mudanças por salvar: "Salve antes de gerar o link." O pedido leva as revisões **que a página mostrou**.
- **Confirmar o envio:** "Gerar o link da proposta?" · "Depois disso, textos, itens e valores não mudam mais. Para corrigir, você cria outra versão." Se houver `live` em aberto: "A versão 1 deixa de valer na hora, e o link dela para de funcionar."
- **Recusado por `stale`:** a página recarrega os dados sozinha (o SvelteKit só faz isso em sucesso), mostra o aviso do contrato no topo, com o foco nele, e só então aceita outro clique.
- **Recusado por `already-approved`:** "O cliente acabou de aprovar a versão 1. Não dá para enviar outra.", com o link para ela.
- **Enviada:** aviso "Link gerado. Copie e mande para o cliente.", o endereço num campo só de leitura e **Copiar link**. O servidor do site só pede o link se a pessoa tem `proposals.write`. Sem JavaScript, o campo pode ser selecionado.
- **Trocar link**, com confirmação: "O link atual para de funcionar na hora. Você precisa mandar o novo ao cliente."
- **Cancelar**, com confirmação: "O cliente não poderá mais abrir nem responder. Não dá para desfazer."
- **Registrar resposta:** Aprovada ou Recusada, com observação ("Só a equipe vê"), e confirmação: "Fica registrado que foi você, e não o cliente, quem marcou. Não dá para desfazer."
- **Encerrada, menos aprovada:** "Criar nova versão", ou "Abrir rascunho" se já existir.
- **Orçamento:** a situação ao lado do título e a lista de versões. "Criar proposta" com mudanças por salvar fica desativado: "Salve antes de criar a proposta." **Aprovado**, a página é só de leitura: "Este é o conteúdo que o cliente aprovou em 25/12/2026. Para mudar algo, duplique o orçamento." (ou "que Ana Lima registrou como aprovado").
- **Aprovação com o editor aberto:** salvar recebe `already-approved`. O editor continua na tela, com o que foi digitado e o texto do contrato, e o botão "Ver o conteúdo aprovado". Nada some sem a pessoa pedir. Aberta de novo, a página traz o aprovado.
- **Cliente preso:** no editor, o nome vira texto com "O cliente não muda depois do primeiro envio." Uma cópia da aba com outro cliente é restaurada com o cliente salvo.

- [ ] **Step 1: Testes que falham**

| Peça | Verificação |
|---|---|
| `/propostas` | Número, versão, título, cliente, situação, validade e total. No celular, título, situação e total. Vazia: "Nenhuma proposta ainda. Elas nascem de um orçamento." com o link. Funciona sem JavaScript |
| Rascunho | Validade passada ou vazia avisa sem impedir de salvar. Erro de item no envio leva ao orçamento |
| Cada confirmação | Com JavaScript, janela; sem ele, a página pergunta, como na exclusão do bloco 1. Clique duplo envia uma vez |
| `stale` no envio | Recarrega, avisa, e o clique seguinte usa as revisões novas |
| `LinkPanel` | Copiar confirma no botão e ao leitor de tela; sem permissão da área de transferência, seleciona o texto. `link-key-changed` mostra o texto e o botão de trocar |
| Leitura | Vê documento e histórico; o HTML e os dados da página não têm link, nem formulários |
| Resposta da empresa | Nunca aparece "o cliente aprovou" |
| Orçamento | As oito situações; travado; cliente preso; editor aberto durante a aprovação |
| Página do cliente (cadastro) | Coluna Situação, com o total aprovado |

- [ ] **Step 2: Rodar e ver falhar. Step 3: Implementar. Step 4: Ver passar** o Vitest inteiro, `check` e `lint`.
- [ ] **Step 5: Commit** `feat(web): propostas da empresa`

---

### Task 9: A página do cliente

**Files:**
- Create: `apps/web/src/routes/p/[token]/{+page.server.ts,+page.svelte,+error.svelte}`, `lib/features/proposals/{ClientAnswer.svelte,count-view.ts}`
- Modify: `src/hooks.server.ts`, `scripts/report-bundle.ts`
- Test: `page.server.spec.ts`, `page.svelte.spec.ts`, `count-view.spec.ts`, `hooks.server.spec.ts`

**Interfaces:**
- Consumes: Tarefas 5 e 7
- Produces: `/p/<token>`, com as actions `aprovar` e `recusar`

**Regras**

1. `load` manda o token no corpo de `open`. Sem conferir o formato na rota: um endereço malformado recebe a mesma página de um inventado. 404 e 503 usam o `+error.svelte` daqui, com o status certo.
2. `hooks.server.ts`, para `/p`: `Cache-Control: private, no-store`, `Referrer-Policy: strict-origin`, `X-Robots-Tag: noindex, nofollow`, e o tema sempre `light`, sem ler o cookie. A sessão **não** é carregada aqui: quem diz se é membro é a API.
3. `robots.txt` continua liberado: bloquear `/p/` impediria o buscador de ler o `noindex`.
4. **Prévia do link:** `<title>` e `og:title` "Proposta de *nome da empresa*"; `og:description` fixa, "Abra para ver a proposta."; `<meta name="robots" content="noindex, nofollow">`. Sem `og:url`, que traria o token, e sem número, cliente ou valores.
5. **Visualização:** depois de montar, só se `document.visibilityState === 'visible'` e não `document.prerendering`; senão, espera a página aparecer. Uma vez por abertura, por `callApi('/public/proposals/viewed')`, com o token no corpo. Falha é ignorada. Para membro e fora de `sent`, nem chama.
6. **Responder em dois passos, sem JavaScript também:** "Aprovar" e "Recusar" são links para `?resposta=aprovar` e `?resposta=recusar`, que mostram o formulário. O segundo toque envia, e é a confirmação. Com JavaScript, o foco vai para o nome.
7. Depois de enviar, `303` para `/p/<token>`: recarregar não reenvia. `already-answered` faz o mesmo. Falha de rede mantém o que foi digitado.
8. No celular, os dois botões ficam presos embaixo, com espaço para a área do sistema, e não cobrem o fim do documento nem o campo com o teclado aberto.
9. Sem Superforms e sem `bits-ui` nesta página: `enhance` do SvelteKit e campos simples.

#### Textos da página do cliente

| Situação | Texto |
|---|---|
| Enviada | "Vale até 31/01/2027, às 23h59 (horário de São Paulo)." Botões "Aprovar" e "Recusar" |
| Formulário de aprovar | "Aprovar a proposta 12" · "Seu nome" · "Este é um aceite comercial. Registramos seu nome, a data e o conteúdo aprovado. Não é uma assinatura digital certificada." · "A resposta é definitiva." · botões "Confirmar aprovação" e "Voltar" |
| Formulário de recusar | "Recusar a proposta 12" · "Seu nome" · "Motivo (opcional)" · "A resposta é definitiva. A empresa recebe seu nome e o motivo." · "Confirmar recusa" e "Voltar" |
| Aprovada · recusada, pelo cliente | "Proposta aprovada por Maria Souza em 25/12/2026 14:30." · "Proposta recusada por …" |
| Registrada pela empresa | "Ateliê Lume registrou esta proposta como aprovada em 25/12/2026 14:30." · "… como recusada …" |
| Vencida | "Esta proposta venceu em 31/01/2027." · "Peça uma nova para Ateliê Lume." Título: "Proposta 12 de Ateliê Lume" |
| Vencida ao responder | Acima do texto de vencida: "O prazo acabou antes da sua resposta. Nada foi registrado." |
| Link não vale mais (404) | "Este link não vale mais" · "Peça um novo para quem enviou a proposta." |
| Link deixou de valer ao responder | O mesmo título · "Sua resposta não foi registrada. Peça um link novo para quem enviou a proposta." |
| Já respondida ao responder | Só a resposta que valeu. Se o nome for outro, a pessoa vê de quem é |
| Alguém da empresa | "Você está vendo como o cliente. Sua visita não conta, e a resposta só pode ser dada por ele." Sem botões |
| 429 | "Tentativas demais. Tente de novo em N minutos." |
| 503 | "Não foi possível abrir a proposta agora. Tente de novo em alguns instantes." com "Tentar de novo" |

- [ ] **Step 1: Testes que falham**

| Peça | Verificação |
|---|---|
| Situações | Cada linha da tabela, com o texto exato |
| `load` | O token vai no corpo e nunca na URL da API; 404 → erro 404; 503 e 429 têm texto próprio |
| `aprovar`, `recusar` | 200 e `already-answered` → 303. Nome vazio: erro no campo, com o resto digitado. `proposal-expired`, `invalid-link` e `member-view`: o texto certo, sem os botões |
| `countView` | Visível: uma chamada. Escondida: nenhuma até aparecer. Pré-carregada: idem. Membro, aprovada e vencida: nenhuma. Montar de novo depois de responder: nenhuma |
| `hooks` | Os três headers e o tema claro com cookie escuro, também em `__data.json` e no erro 404 |
| Prévia | O `<head>` não contém total, número, cliente, título nem o token |
| Sem JavaScript | Aprovar e recusar do começo ao fim |
| 375 px | Botões ao alcance; com o teclado aberto, campo e confirmação visíveis |

- [ ] **Step 2: Rodar e ver falhar. Step 3: Implementar. Step 4: Ver passar.** `pnpm run build` e `bundle:report`: `/p/[token]` abaixo de 100 KB.
- [ ] **Step 5: Commit** `feat(web): proposta para o cliente`

---

### Task 10: Ponta a ponta

**Files:**
- Create: `apps/web/tests/accounts/proposals.e2e.ts`
- Modify: `tests/accounts/{helpers.ts,a11y.e2e.ts,budgets.e2e.ts,customers.e2e.ts}`

`helpers.ts` ganha `sendProposal(page, budget, changes?)`, que cria e envia pela API com a sessão da página e devolve o endereço `/p/…`. O cliente é sempre `newPerson`: outro navegador, sem sessão e com outro IP.

- [ ] **Step 1: Cenários**

| Cenário | Verificação |
|---|---|
| Do orçamento ao aceite | Pela tela: orçamento de R$ 74,03, criar proposta, condições, validade, gerar e copiar o link. O cliente abre e aprova. A empresa vê Visualizada, depois Aprovada, com o nome; o e-mail chega a quem enviou, com botão que abre a proposta |
| Recusa e versão 2 | O motivo aparece para a empresa e não para o cliente; a versão 2 traz os textos; o link 1 ainda mostra a recusa |
| Resposta perdida | A primeira resposta é gravada e a conexão cai antes de voltar. O segundo toque mostra "Aprovada por Maria Souza", sem erro |
| Versão nova com o cliente lendo | A página do cliente está aberta no formulário; sai a versão 2; confirmar diz que o link não vale e que nada foi registrado. A versão 2 continua sem resposta |
| Orçamento alterado depois do envio | Muda para outro total, o cliente aprova, e lista, página, cliente e cópia mostram R$ 74,03 |
| Conferência vencida | Outra pessoa muda o orçamento com o rascunho aberto; gerar link é recusado, a página mostra o valor novo, e o segundo clique envia |
| Editor aberto na aprovação | Salvar é recusado, o que foi digitado continua, e a página aprovada abre pelo botão |
| Links que não valem | Trocado, cancelado, substituído e inventado: mesma tela, mesmo status e mesmos headers |
| Vencida | Inserida vencida direto no banco de teste: só empresa, número e data, também no código da página |
| Prévia do WhatsApp | Um pedido com o navegador dele, sem executar nada: continua Enviada, e o `<head>` só tem o nome da empresa |
| Alguém da empresa | Vê o aviso, sem botões; continua Enviada |
| Funções | Vendas faz tudo; Leitura vê a proposta sem o link, nem no código da página |
| Outra empresa | O endereço de uma proposta com o `slug` de outra empresa da mesma pessoa: "Página não encontrada" |
| Sem JavaScript | O cliente aprova; a empresa cria, salva, envia e seleciona o link |
| Celular e teclado | Os dois lados a 375 px, sem rolagem horizontal, e só com o teclado |
| Acessibilidade | axe em todas as telas novas: 2 temas, 1280 e 375 px; a do cliente, com cookie escuro, continua clara |
| Endereço do token | Nenhum pedido do navegador leva o token na URL, fora a própria página, e nenhum `Referer` o contém |

- [ ] **Step 2: Rodar** as duas suítes do Playwright, uma depois da outra, até passar.
- [ ] **Step 3: Quebrar de propósito, uma por vez, e ver um teste falhar:** as policies das 2 tabelas; `proposals_by_link` sem o hash; o prazo e a situação em `proposals_answer`; a policy de eventos do link; o gatilho (conteúdo, estados finais, exclusão, assinatura do cliente); os dois índices únicos parciais; a chave composta do orçamento; `status = 'sent'` na resposta; a trava do orçamento no envio; cada uma das duas revisões; a máscara do CPF; `source` na resposta pública; a conferência de membro em `viewed` e em `answer`; o limite por link; `proposals.write` nas rotas de link; a leitura do documento aprovado na página, na lista e na duplicação; `app_day_end` trocado pela meia-noite; a conferência de página visível; e os três headers de `/p`.
- [ ] **Step 4: Commit** `test(web): propostas de ponta a ponta`

---

### Task 11: Medição, documentação e revisão

**Files:**
- Modify: `docs/security/{security-architecture,threat-model,security-checklist,security-test-results}.md`, `docs/specs/etapa-5-modulos-comerciais.md` (marcar os 12 critérios, com o teste de cada um), `docs/architecture/modelo-de-dados.md`, `docs/decisions/0018-*.md` (o terceiro contexto passou a escrever), `docs/setup/ambiente-de-desenvolvimento.md`, `README.md`
- Create: `docs/planning/etapa-5-bloco-3-decisoes-e-pendencias.md`

- [ ] **Step 1: Medir**, numa transação desfeita, com 20 mil orçamentos e 40 mil propostas: lista de orçamentos e de propostas com e sem filtro de situação, contagem, última página, busca e página de um cliente, todas em até 50 ms no banco. Medir também enviar, abrir e aprovar com 200 itens no tamanho máximo, e o JavaScript inicial das telas novas.
- [ ] **Step 2: Revisão independente** do intervalo de commits, com o "Foco da revisão" deste plano. Corrigir o importante, cada item com teste que falha antes; o resto vai para as pendências.
- [ ] **Step 3: Suítes completas** da API e do site, uma por vez, e `api.ps1 check`.
- [ ] **Step 4:** registrar para a Etapa 7: o proxy de produção não pode gravar o caminho de `/p/` nos logs de acesso. A API e o servidor do site não gravam; ele gravaria.
- [ ] **Step 5: Commit** `docs: resultados do bloco 3 da Etapa 5`
- [ ] **Step 6:** subir a API e o site de novo para a pessoa testar.

---

## Ensaio no banco

Feito em 25/12/2026, em `app_test`, como `app_user` e como `app_owner`, numa transação desfeita no fim, com a [migration](#a-migration) inteira. Duas empresas, três pessoas e uma proposta em cada situação.

| # | Pergunta | Esperado | Resultado |
|---|---|---|---|
| 1 | `app_today()` e `app_day_end()` acertam o dia às 02h59 e às 03h00 UTC? | 23h59 de um dia e 00h00 do seguinte | 02h59 UTC ainda é dia 31; 03h00 já é dia 1º. O fim do dia é 23h59min59,999999s |
| 2 | O link lê só a própria proposta, e nada em outras tabelas? | 1 linha, e zero nas outras | 1 linha, e zero em sete outras tabelas |
| 3 | Link inventado, trocado, cancelado e de outra empresa leem algo? | Zero linhas | Zero linhas no inventado, no trocado e no cancelado |
| 4 | O `UPDATE` pelo link passa com a policy de leitura e a de escrita juntas? | Sim, no prazo; zero linhas fora dele | Passa no prazo; zero linhas fora dele |
| 5 | Aprovar sem nome, cancelar ou mudar conteúdo pelo link? | Recusado | `42501` sem nome; o gatilho recusa cancelar, mudar conteúdo e trocar o link. Excluir: nenhuma linha, sem erro |
| 6 | O link insere `viewed` e `approved` depois do `UPDATE`, na mesma transação? | Sim: a policy enxerga a linha já alterada | Sim, e antes do `UPDATE` o mesmo evento é recusado |
| 7 | O link insere evento falso, de outra proposta ou repetido? | `42501`, `42501` e `23505` | `42501`, `42501` e `23505` |
| 8 | O gatilho recusa mudar conteúdo e sair de estado final, também como `app_owner`? | Sim | Sim, também como `app_owner` |
| 9 | Excluir rascunho funciona com o gatilho dos eventos? E enviada? | Sim; não | Sim; não |
| 10 | Excluir uma empresa **sem** proposta enviada continua funcionando? | Sim | Sim, e também com um rascunho. Com enviada, recusado |
| 11 | Excluir a conta de quem criou e enviou passa pelo gatilho? | Sim: os dois autores ficam nulos | Sim: os autores ficam nulos em todas |
| 12 | Cancelar a v1 e enviar a v2 na mesma transação passa pelo índice único parcial? | Sim, nesta ordem | Sim nesta ordem; na contrária, `23505` |
| 13 | A empresa assina pelo cliente ou inventa visualização? | Recusado | Recusado: a coluna pelo gatilho; o evento e o evento sem pessoa pela policy |
| 14 | `INSERT` com `status` ou `link_hash` | `42501` | `42501` |
| 15 | Quanto custa o gatilho com um documento de 560 KB? | Poucos milissegundos por `UPDATE` | 173 ms no envio, com a gravação do documento; 32 e 58 ms nas trocas de link. É o maior documento possível, e aceita-se |
| 16 | Lista de orçamentos com `state`, com 20 mil orçamentos e 40 mil propostas: `LATERAL` ou `DISTINCT ON`? | Até 50 ms | A página sai em 1 a 2 ms com `LATERAL`. **A contagem com filtro não:** 252 ms com `LATERAL`. Agrupando por orçamento, 75 ms. Ver a Tarefa 6 |
| 17 | `down` e `up` em sequência | Sem erro, e nada sobra | Sem erro; as 6 policies voltam |

As regras 2 a 9, 12 e 13 **têm de ser ensaiadas antes de qualquer código**: se uma falhar, muda o desenho. As outras podem ser corrigidas no caminho.

O ensaio **não** alcança o que pede duas conexões: aprovar duas vezes, aprovar × versão nova, aprovar × trocar link e os dois rascunhos juntos. Esses casos têm teste nas Tarefas 3 a 6. O que eles precisam provar é que, depois de esperar pela trava, o banco confere de novo a condição do `UPDATE` **e** a da policy.

## O que o bloco 4 encontra pronto

| O bloco 4 precisa de | Onde fica |
|---|---|
| Dados do PDF da proposta | `ProposalDocument`, já com CPF mascarado e datas prontas |
| PDF do orçamento aprovado | `GET /budgets/{id}` já traz o conteúdo aprovado |
| PDF e logo pelo link | `ProposalLinkTx` ganha um método, e `tenant_logos`, uma policy; a logo entra no topo da folha |
| Indicadores e série | `proposal_state`, `closed_at` no dia certo e `total` em coluna |
| Atividades recentes | `proposal_events` |
| `seed-demo` | O caminho normal: criar, enviar e responder pela API |

## Critérios de pronto e onde cada um é provado

| Critério da especificação | Tarefa | Prova |
|---|---|---|
| Do orçamento ao aceite, com o cliente sem sessão | 10 | Cenário "Do orçamento ao aceite" |
| Enviada não muda, nem direto no banco | 1, 4 | `proposta_enviada_nao_muda`, `estados_finais_sao_finais`, `enviar_congela_tudo` |
| Direto no banco, o link só lê e responde à própria | 1 | `link_so_alcanca_a_propria_proposta`, `link_so_responde`, `link_so_registra_o_que_aconteceu` |
| Trocado, cancelado e inventado: mesma resposta; vencido não aceita aprovação | 5, 10 | `todo_link_que_nao_vale_responde_igual`, `vencida_nao_aceita_resposta`; cenário "Links que não valem" |
| Aprovar duas vezes, ou com versão nova saindo: um resultado | 5 | `aprovar_duas_vezes`, `aprovar_enquanto_sai_versao_nova` |
| Orçamento alterado depois do envio: trava, mostra e duplica o aprovado | 6, 10 | `aprovado_mostra_o_que_foi_aprovado`, `aprovado_nao_se_edita`, `duplicar_parte_do_aprovado`; cenário "Orçamento alterado depois do envio" |
| Alterado durante a conferência: não sai sem nova conferência | 4, 8, 10 | `enviar_confere_as_duas_revisoes`; cenário "Conferência vencida" |
| Vencida não entrega valores nem PDF | 5, 10 | `vencida_nao_entrega_nada`; cenário "Vencida". O PDF não existe neste bloco: o bloco 4 repete a prova |
| Link copiado de novo é o mesmo | 4 | `link_copiado_e_o_mesmo` |
| CPF nunca inteiro em resposta pública; e-mail sem texto do cliente | 3, 5 | `documento_mostra_so_o_necessario`, `resposta_publica_nao_vaza`, `aviso_por_email` |
| Prévia não conta; membro não responde | 5, 9, 10 | `abrir_nao_conta_como_visualizacao`, `membro_ve_como_o_cliente`, `countView`; cenários "Prévia do WhatsApp" e "Alguém da empresa" |
| Token fora de logs, auditoria e eventos; Leitura não o recebe | 3, 4, 5, 10 | `logs_nao_contem_segredos`, `token_so_onde_deve`, `leitura_ve_sem_link`, `leitura_nao_recebe_link` |

## Fora deste bloco

PDF, logo e rotas `/pdf` e `/logo`, painel e propostas no `seed-demo` (bloco 4). Enviar a proposta por e-mail ou WhatsApp a partir do sistema, lembretes de vencimento, comentários do cliente, mais de um link por proposta, assinatura digital, desfazer uma aprovação e exportar o histórico não fazem parte da Etapa 5.

## Contradições e lacunas da especificação

Cada uma com a escolha feita neste plano.

**Contradições**

1. **6.1, `closed_at` "é o fim da validade" × 4.7, "conta no dia em que venceu":** a meia-noite cai no dia seguinte. Fica o último instante do dia.
2. **4.5, "o nome de quem respondeu" × 4.4, "nunca apresenta como aceite do cliente":** numa resposta registrada pela empresa, a página pública mostra o nome da empresa, não o da pessoa.
3. **15, "gravada no `.env`":** a API não escreve configuração. O script faz isso.
4. **6.2, "a logo aparece" nesse contexto:** a tabela só nasce no bloco 4. A policy dela também.
5. **Critério 8 fala do PDF,** que é do bloco 4. Aqui se prova a parte dos valores.
6. **4.5, "Aprovar pede o nome", × 10, corpo com `note` para as duas decisões:** aprovar com motivo é recusado na rota pública. Na da empresa, a observação vale para as duas.
7. **4.5, a prévia mostra "só" o nome da empresa:** sem descrição, alguns aplicativos copiam o começo da página, com valores. Vai uma frase fixa, sem dados.
8. **Rótulos da Etapa 3 e resposta única da Etapa 1:** o código diz "Rejeitada" e "Expirada", e o modelo de ameaças pede resposta idêntica também para vencido. Vale a especificação da Etapa 5, e os documentos são corrigidos na Tarefa 11.

**Lacunas**

9. **Trocar o link de uma aprovada ou recusada:** permitido.
10. **Registrar resposta depois da validade:** recusado. É preciso uma versão nova.
11. **O que o congelado guarda para a página do orçamento e a duplicação:** título, observações, validade e catálogo do orçamento, fora da resposta pública.
12. **Item do catálogo que sumiu depois da aprovação:** na cópia, vira avulso.
13. **Tipos de evento:** a lista não existe. São sete, com `superseded` separado de `canceled`, para a equipe distinguir "cancelei" de "mandei outra".
14. **Pessoa excluída:** `sent_by` e `created_by` ficam vazios, e o gatilho aceita só essa mudança. Os eventos guardam o identificador, sem chave.
15. **Validade do rascunho quando a do orçamento falta ou passou:** vazia, e a pessoa escolhe.
16. **Orçamento com só um rascunho de proposta:** não pode ser excluído antes de excluir o rascunho. A regra "sem nenhuma proposta" é seguida ao pé da letra.
17. **Orçamento arquivado com rascunho:** arquivar passa, enviar não.
18. **Cliente arquivado:** um orçamento que já existia ainda pode gerar proposta, como já pode ser editado.
19. **Rascunho aberto quando o cliente aprova a versão anterior:** fica, e só pode ser excluído.
20. **Dados do cliente ou da empresa mudados entre conferir e enviar:** as duas revisões não os cobrem. O documento sai com os dados do momento do envio, e a página mostra a folha final logo depois. Conferir também esses exigiria mais duas revisões no contrato.
21. **Mais de 100 trocas de link:** o histórico mostra os 100 eventos mais novos.
22. **`open` sem token válido × 422:** token malformado é 404, para não distinguir.
23. **Motivo da recusa na página pública:** não aparece, porque o link pode ser repassado.
24. **Título na lista de orçamentos aprovados:** continua o atual, que é o que a busca lê. Na página, vale o aprovado.
25. **Filtro `state`:** exato, com `open` e, em orçamentos, `none`.
26. **Visualização sem JavaScript, ou só no plano de fundo:** não conta.
27. **Logs do proxy de produção:** gravariam `/p/<token>`. Vai para a Etapa 7.

## Decisões a confirmar

**Situação em 2026-12-26:** tomadas como estão escritas abaixo, com conferência depois.

Da mais cara para a mais barata de mudar depois. Todas já têm uma escolha feita no plano.

1. **Proposta vencida não pode ser marcada como aprovada.** Se o cliente disser "sim" pelo telefone um dia depois do prazo, é preciso criar outra versão, com validade nova, e registrar nela. A alternativa é aceitar o registro atrasado, e aí o painel teria de contar uma vencida que virou aprovada.
2. **O que o cliente vê quando foi a empresa que registrou a resposta:** "Ateliê Lume registrou esta proposta como aprovada", sem o nome de quem registrou. E o motivo de uma recusa nunca aparece no link, só para a equipe.
3. **Dá para trocar o link mesmo depois de aprovada ou recusada.** O link antigo para de funcionar, inclusive para o cliente que quiser rever o que aprovou. Serve para quando o link vazou.
4. **A validade fica em branco quando o orçamento não tem uma,** e a pessoa precisa escolher antes de gerar o link. A alternativa é sugerir um prazo, como 15 dias.
5. **Um orçamento que só tem um rascunho de proposta não se exclui de uma vez:** primeiro o rascunho, depois o orçamento. É um passo a mais, em troca de nunca apagar uma proposta sem querer.
6. **Propostas de orçamentos arquivados continuam na lista de propostas,** com a marca "Arquivado", e um cliente arquivado ainda pode receber proposta de um orçamento que já existia.
