# Etapa 6, bloco 3 — Administração do Moxeva: plano de implementação

> **Situação:** **aprovado em 2026-12-31**, com as [cinco recomendações do fim](#escolhas). A programação foi feita no mesmo dia, a partir de `56dc930` ([relatório](etapa-6-bloco-3-decisoes-e-pendencias.md)). **Falta o passo 1 da Tarefa 8**, no computador de desenvolvimento. A migration, os privilégios e as recusas foram ensaiados num banco temporário, já apagado ([resultados](#ensaio-no-banco)).
>
**Só quer ver o que foi escolhido?** Vá direto às [escolhas](#escolhas) e ao [que acontece com uma empresa suspensa](#o-que-acontece-com-uma-empresa-suspensa).

**Objetivo:** quem administra o Moxeva vê as empresas, o plano e o uso de cada uma, troca o plano, suspende e reativa, sem conseguir ver clientes, valores nem propostas, e tudo o que faz fica registrado.

**Arquitetura:** uma migration cria `platform_admins`, `platform_sessions` e `tenant_blocks`, dá ao `app_admin` só as colunas de que ele precisa e põe um gatilho que recusa mudanças numa empresa suspensa. Um módulo novo, `platform`, atende `/v1/admin/*` por uma conexão própria ao banco, com sessão própria. O acesso é dado e tirado por um comando no servidor. A suspensão é conferida no `Authorized`, o ponto que já confere a permissão, e de novo no banco. No site, `/admin` é uma área à parte, que só o servidor do site consegue chamar.

**Stack:** a do bloco 2. **Nenhuma biblioteca nova.** Uma configuração nova e opcional, `ADMIN_DATABASE_URL`.

**Especificação:** [etapa-6-administracao-e-assinaturas.md](../specs/etapa-6-administracao-e-assinaturas.md), seções 3, 4 (itens 3 a 5), 5.2, 7.1, 7.2, 8, 9, 10.1 a 10.4, 11, 12 (**bloco 3**), 13 e 15, e as decisões 4, 5 e 10. Decisão de arquitetura: [ADR-0020](../decisions/0020-administracao-com-acesso-minimo.md), aceita junto com este plano.

**Depende de:** bloco 2, na `main` desde `6de5a49`. Os nomes de arquivos, tabelas e funções foram conferidos em `121d274`.

> **A administração não vai para a internet sem o segundo fator de login, que é da Etapa 7.** Neste bloco, a API se recusa a iniciar se `ADMIN_DATABASE_URL` estiver definida com `API_ENV=production`. Até lá, ela só funciona no computador de desenvolvimento.

## O que acontece com uma empresa suspensa

Suspender vale **na hora**, para a empresa inteira. Nada é apagado, e reativar devolve tudo como estava.

| Quem | O que vê | O que ainda faz | O que não faz |
|---|---|---|---|
| **Pessoas da empresa** | Entram normalmente. Uma faixa no topo de todas as páginas diz que a empresa está suspensa, desde quando e o motivo. Os botões de criar e mudar somem | Ler tudo: clientes, catálogo, orçamentos, propostas, painel, plano, membros e auditoria, cada um conforme a função que já tem. Baixar o PDF de orçamentos e propostas. Sair da empresa. Usar normalmente as outras empresas de que participam | Criar, editar, arquivar, enviar, cancelar, convidar, mudar função, trocar a logo, mudar de plano. A API e o banco recusam, mesmo fora das telas |
| **Cliente que abre um link de proposta** | "Este link não vale mais. Peça um novo para quem enviou a proposta." É a mesma página de um link trocado: **ele não fica sabendo da suspensão** | Nada | Ver, baixar o PDF, aprovar ou recusar |
| **Pessoa convidada** | O convite abre, mas ao aceitar lê: "Não é possível entrar nesta empresa agora. Fale com quem convidou você." | Aceitar depois da reativação, se o convite não tiver vencido | Entrar agora. O convite não se perde |
| **Dono do Moxeva** | A empresa marcada como "Suspensa", com data e motivo | Trocar o plano, mudar o motivo e reativar | Ver clientes, valores, propostas ou documentos dela |

Convém saber antes de suspender alguém:

- **O tempo não para.** Uma proposta que vence durante a suspensão continua vencida depois, e um convite também. A empresa cria uma versão nova ou reenvia o convite.
- **Hoje, "baixar" é só PDF, um por um.** As planilhas com todos os dados são do bloco 5.
- **Pedir o encerramento da empresa** com ela suspensa será possível, mas isso é do bloco 4.
- **A suspensão é da empresa, não da pessoa.** Um Dono suspenso ainda pode criar outra empresa, até o limite de 5.
- **Ninguém é avisado por e-mail.** O envio de e-mail de verdade é da Etapa 7. A pessoa descobre ao entrar.
- **O que já estava gravado fica.** Se alguém apertou "Salvar" um instante antes, vale o que terminar primeiro.

**Para quem não está suspenso, nada muda:** nem telas, nem links, nem velocidade perceptível.

## Restrições globais

- Valem as dos planos da Etapa 5, blocos [1](etapa-5-bloco-1-plano.md#restrições-globais), [2](etapa-5-bloco-2-plano.md#restrições-globais), [3](etapa-5-bloco-3-plano.md#restrições-globais) e [4](etapa-5-bloco-4-plano.md#restrições-globais), e do [bloco 2 da Etapa 6](etapa-6-bloco-2-plano.md#restrições-globais).
- **Nenhuma rota, tela ou configuração dá o acesso de administrador.** Só o comando.
- **Quem não é administrador recebe exatamente o 404 de um endereço que não existe:** mesmo status, mesmo corpo, mesma página.
- **O código da administração só usa a conexão do `app_admin`.** As exceções são duas funções da autenticação, que continuam na conexão comum: reconhecer a sessão comum e conferir a senha. O `app_admin` não lê nem uma nem outra.
- **Ação e registro na mesma transação.** Sem registro, não há ação, e isso inclui abrir a página de uma empresa.
- **Nenhum privilégio de tabela inteira ao `app_admin`** nas tabelas que já existem, fora `plans`. Coluna nova não chega a ele sem uma migration que o diga.
- Nenhuma resposta da administração traz `tenant_id` nem `user_id`: a empresa é identificada pelo endereço dela (`slug`).
- "Administração do Moxeva", sempre por extenso, para ninguém confundir com o Administrador da empresa.
- Lista de empresas: até **100 ms** no banco, com mil empresas.
- WCAG 2.2 AA nos dois temas, a partir de 375 px. **Tudo neste bloco funciona sem JavaScript.**
- Uma suíte pesada por vez. Um commit por tarefa, na ramificação do bloco, que só entra na `main` depois da conferência.

## Foco da revisão

Oito situações que um teste comum deixaria passar:

1. **A área responde diferente a quem não é administrador:** um 401 em vez de 404, um 405 no método errado, um cabeçalho ou um tempo muito diferente. Tarefa 3.
2. **Uma regra do `app_admin` vale também para a dona das tabelas.** `app_owner` participa de `app_admin` e herda as regras dele. Sem `current_user = 'app_admin'`, a dona passaria a ver todas as empresas, e testes que contam com o isolamento dela passariam a mentir. Tarefa 1.
3. **Uma rota nova esquece a suspensão.** O padrão é recusar tudo que não seja `GET`; quem precisa passar é que se declara. Tarefa 5.
4. **O pedido passou pela conferência e a suspensão chegou antes de ele gravar.** Quem pega é o gatilho. Tarefa 5.
5. **O convite e o link do cliente não passam por `Authorized`.** Tarefa 5.
6. **Passar o mouse num link registra "abriu a página da empresa".** O site carrega páginas antes do clique (`data-sveltekit-preload-data="hover"` em `app.html`). Precisa ser desligado na administração. Tarefa 6.
7. **O proxy do navegador chega a `/v1/admin` por um caminho disfarçado:** `/api/v1/x/../admin`, `%2e%2e`, `//`, `%61dmin`. Tarefa 6.
8. **A empresa descobre, pela auditoria, quem é o administrador,** ou que alguém abriu a página dela. Tarefas 1 e 4.

## Diferenças em relação à especificação

**Não combina com o que já existe**

- **Os Donos vêm de `users`, que não tem RLS.** A especificação diz que a administração vê nome e e-mail dos Donos. No banco, o privilégio por coluna não distingue Dono de outra pessoa: o `app_admin` alcança o nome e o e-mail **de qualquer conta**. A API só devolve os dos Donos. [Risco aceito](#riscos-aceitos). Se errado: RLS em `users`, que mexe em todo o login, ou uma função no banco só para isso.
- **"A API só lê `platform_admins`"** era a especificação. A API comum não lê nem isso: quem confere é a conexão da administração. Se errado: um `GRANT`.
- **`/admin/empresas/[id]` vira `/admin/empresas/[slug]`,** e o mesmo na API. O identificador é o `tenant_id`, que nunca sai numa resposta. Se errado: um parâmetro.

**Mudei para ficar mais simples ou mais exato**

- **`tenant_blocks` nasce só com `suspended`.** `closing` e `until` entram no bloco 4, junto com quem os usa. Se errado: uma linha no `CHECK` e uma coluna.
- **Uma rota a mais, `GET /v1/admin/session`,** para o site saber se mostra a tela da senha. Se errado: uma rota.
- **Uma ação a mais na auditoria, `platform.login_failed`.** Sem ela, alguém tentando adivinhar a senha da administração não deixaria rastro ali. Se errado: uma linha na lista de ações.
- **Cada ação que a empresa pode ver gera duas linhas na auditoria:** uma da administração, com quem fez, e uma da empresa, sem o nome, o IP nem o navegador. A regra que a empresa usa para ler a auditoria não muda, e não há como o nome vazar por ela. Se errado: uma linha só e uma regra de leitura mais complicada.
- **O link de uma empresa suspensa para, mas a proposta não muda.** Reativada a empresa, o mesmo link volta a abrir. Se errado: cancelar as propostas ao suspender, o que não teria volta.

**Decisões que a especificação deixa em aberto**

- **Quem não entrou também recebe 404 em `/admin`,** e não a tela de login. Se errado: um redirecionamento.
- **Trocar o plano pela administração vale na hora, também para descer,** e apaga uma troca marcada pelo Dono. Nada é apagado: vale a regra de quem está acima do limite. Se errado: uma condição.
- **Um convite a uma empresa suspensa responde `tenant-unavailable`,** sem dizer "suspensa": quem ainda não entrou não precisa saber. Se errado: um tipo de erro.
- **Uma recusa por suspensão não vai para a auditoria.** Não é tentativa de abuso, e a faixa já explica. Se errado: uma chamada.
- **A conta de quem administra não pode ser excluída** enquanto tiver o acesso. O banco recusa. Só importa no bloco 6. Se errado: um `ON DELETE`.
- **Repetir o comando, ou pedir uma situação que já é a atual,** responde bem e não registra nada. Se errado: uma condição.
- **Não existe um limite de administradores,** e não há como um tirar o outro pela tela. Se errado: uma contagem no comando.

### Riscos aceitos

| Risco | Por quê |
|---|---|
| O `app_admin` alcança nome e e-mail de qualquer conta | Já é assim com `app_user`. Não alcança senha, sessão nem a que empresa interessa fora dos vínculos. Está na ADR-0020 |
| Sem segundo fator | Só no computador de desenvolvimento. A API não inicia em produção com a administração ligada |
| Quem tem o servidor tem o comando | Quem chega ao servidor já tem a senha da dona das tabelas |
| O Dono desfaz uma troca de plano feita pela administração | Nada é cobrado. [Escolha 2](#escolhas) |

---

## Ensaio no banco

Feito em 2026-12-31, num PostgreSQL 18.7 temporário, já apagado, com todas as migrations de `121d274`. Os dados foram inventados: **o banco de desenvolvimento não foi tocado nem lido**.

**A migration**

| Ensaiado | Resultado |
|---|---|
| Aplicar, como `app_owner` | Menos de 0,1 s num banco pequeno; 0,1 s com mil empresas, 109.700 clientes e 139.800 propostas |
| Desfazer | Tabelas, privilégios, regras, gatilhos e índices idênticos aos de antes |
| Desfazer e refazer pelo registro das migrations, com o comando `migrate` | Idem; `migrate` aplica de novo |
| Desfazer com uma empresa suspensa | Ela volta a funcionar, e a auditoria fica |
| **Os testes atuais da API, sem mudar o código, no banco já atualizado** | Dos 468 de integração, 467 passam. O que falha é um inventário (`toda_tabela_de_empresa_tem_caso_de_isolamento`), que pede um caso para `tenant_blocks`. A Tarefa 1 o acrescenta. Os outros testes passam todos |

O último item diz que a API antiga funciona com o banco novo. Se for preciso voltar atrás no código, não é preciso desfazer o banco.

**O que o `app_admin` alcança, coluna por coluna**

Conectado direto, com a senha dele, e comparado com o catálogo do PostgreSQL. **Tudo o que não está aqui é recusado.**

| Tabela | Lê | Grava |
|---|---|---|
| `tenants` | `id`, `slug`, `name`, `created_at` | — |
| `users` | `id`, `name`, `email` | — |
| `tenant_memberships` | `tenant_id`, `user_id`, `role_key` | — |
| `tenant_invitations` | `tenant_id`, `accepted_at`, `revoked_at`, `expires_at` | — |
| `customers` | `tenant_id`, `archived_at` | — |
| `proposals` | `tenant_id`, `version`, `sent_at` | — |
| `subscriptions` | `tenant_id`, `plan_key`, `next_plan_key`, `next_plan_on` | Muda as três do plano |
| `plans` | Tudo | — |
| `tenant_blocks` | Tudo | Cria (`tenant_id`, `kind`, `reason`), muda `reason`, exclui |
| `platform_admins` | Tudo | — |
| `platform_sessions` | Tudo | Cria (`token_hash`, `user_id`, `session_id`), renova, exclui |
| `audit_logs` | Só linhas da administração, sem `ip_hash`, `user_agent` nem `request_id` | Só acrescenta, e só `platform.*` |
| `auth_tokens`, `budget_counters`, `budget_events`, `budget_items`, `budgets`, `catalog_items`, `customer_contacts`, `permissions`, `proposal_events`, `role_permissions`, `roles`, `tenant_logos`, `user_sessions` | **Nada** | **Nada** |

`SELECT *` foi tentado nas 25 tabelas: passa só em `plans` e nas três novas.

**As recusas**

| Ensaiado | Resultado |
|---|---|
| `app_admin` lê o nome de um cliente; documento, total ou link de uma proposta; senha; e-mail de um convite; condições da empresa; IP da auditoria | Tudo recusado |
| `app_admin` muda empresa, pessoa ou preço de plano; cria ou exclui assinatura; exclui cliente; dá acesso a alguém; vira `app_user` ou `app_owner` | Tudo recusado |
| `app_admin` cria bloqueio de outro tipo, com motivo fora da lista ou com data antiga | Tudo recusado |
| `app_admin` grava ação sem dizer quem fez; ação da empresa em nome dela; `tenant_viewed` na trilha da empresa; nome ou IP na trilha da empresa | Tudo recusado |
| `app_admin` muda ou apaga um registro | Recusado |
| `app_user` lê ou grava `platform_admins` e `platform_sessions`; cria, muda ou tira uma suspensão; grava `platform.*` | Tudo recusado |
| A empresa lê a auditoria dela | Só as linhas dela, como antes |
| A dona das tabelas lê empresas, clientes e auditoria | Zero linhas, como antes. **Sem a condição `current_user`, leria todas** |

**A sessão administrativa**

| Ensaiado | Resultado |
|---|---|
| Criar para quem não é administrador, ou para uma sessão comum que não existe | Recusado |
| 31 minutos sem uso; 8 horas e 1 minuto desde a senha | Não vale mais, nos dois casos |
| Esticar além de 8 horas | Recusado |
| Sair da conta; retirar o acesso | A sessão administrativa some junto, nos dois casos |
| Excluir a conta de quem administra | Recusado |

**A suspensão**

| Ensaiado, como `app_user` | Resultado |
|---|---|
| 20 gravações, nas 14 tabelas em que a empresa grava, antes de suspender | Todas passam |
| As mesmas 20, com a empresa suspensa | Todas recusadas, com o código próprio `MX001` |
| As mesmas 20 em outra empresa | Todas passam |
| Ler os dados; ler a própria suspensão, de dentro e pela lista de empresas | Funciona |
| Ler a suspensão de outra empresa, ou sem contexto | Nada |
| Sair da empresa: travar a empresa, apagar o vínculo, cancelar os convites de quem sai e registrar | Funciona |
| Link do cliente: achar a proposta, marcar como vista, responder | Não acha; as gravações são recusadas |
| Suspender durante uma gravação que já tinha começado | A gravação seguinte, dentro dela, é recusada, e tudo o que ela fez é desfeito |
| Suspender com a empresa e a assinatura travadas por outro pedido | Não espera: 0,05 s |
| Trocar o plano pela administração, com a empresa suspensa | Funciona |

**Duas armadilhas achadas no ensaio**

- **Conferir a suspensão dentro da regra de `proposals` quebra o link:** `infinite recursion detected in policy`. A regra de `tenant_blocks` já olha para `proposals`. A condição vai na consulta.
- **Escrita do jeito óbvio, a página de registros levou cerca de 450 ms,** com 10 mil registros da administração entre 310 mil. Com `current_user` escrito direto na regra, e não como `(SELECT current_user)`, caiu para 25 ms. Escolhendo antes os 25 registros, e só então buscando os nomes, para 4 ms.

**Tempo**, com mil empresas, 5 delas com 10 mil clientes e 20 mil propostas:

| Consulta | Mediana | Pior de 7 |
|---|---|---|
| Lista de empresas, com uso e Donos: primeira página, última, com busca e com filtros | 0,5 a 10 ms | 17 ms |
| Contagem do total | 0,3 a 8 ms | 14 ms |
| Registros da administração | 4 a 5 ms | 7 ms |
| O gatilho, em cada gravação de uma empresa | De 0,01 a 0,04 ms a mais | — |

O plano genérico foi incluído (`plan_cache_mode = force_generic_plan`).

**Cópia de segurança e contagem só com o `app_owner`**, sem a senha do `postgres`:

| Ensaiado | Resultado |
|---|---|
| `pg_dump` direto | **Recusado:** "query would be affected by row-level security policy". Era o esperado |
| Contar com o `FORCE` desligado numa transação desfeita no fim | Conta tudo, e o `FORCE` continua ligado depois |
| Copiar o banco inteiro com `CREATE DATABASE … TEMPLATE` | Contagem e impressão digital iguais em todas as tabelas; regras e privilégios idênticos. Recusado se alguém estiver conectado |
| Voltar, trocando o nome dos bancos | Tudo igual ao de antes, e `app_user` e `app_admin` conectam |
| Arquivo: `pg_dump` de uma cópia com o `FORCE` desligado, restaurado num banco novo | Dados iguais. **O `FORCE` volta desligado** e precisa ser religado; depois disso, o esquema também fica idêntico |

**Não ensaiado:** o Windows; a API e o site deste bloco, que não existem; a senha do `app_admin` no computador de desenvolvimento, que é o primeiro passo da [Tarefa 8](#task-8-ponta-a-ponta-medidas-e-o-computador-de-desenvolvimento).

## A migration

`database/migrations/20270101000001_platform.up.sql`. A última hoje é `20261231000001_subscriptions`; se surgir outra antes, este número muda.

```sql
-- Administração do Moxeva e suspensão de empresas (especificação da Etapa 6, seções 5.2 e 7).

-- Quem administra o Moxeva. Só o comando do servidor grava, com a dona das tabelas. Sem cascata: a
-- conta de quem administra não some antes de o acesso ser retirado.
CREATE TABLE platform_admins (
  user_id uuid PRIMARY KEY REFERENCES users,
  granted_at timestamptz NOT NULL DEFAULT now()
);

-- Some com a sessão comum e com o acesso. Uma por sessão comum.
CREATE TABLE platform_sessions (
  token_hash bytea PRIMARY KEY CHECK (octet_length(token_hash) = 32),
  user_id uuid NOT NULL REFERENCES platform_admins ON DELETE CASCADE,
  session_id uuid NOT NULL UNIQUE REFERENCES user_sessions ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  last_seen_at timestamptz NOT NULL DEFAULT now(),
  expires_at timestamptz NOT NULL DEFAULT now() + interval '8 hours',
  CHECK (expires_at <= created_at + interval '8 hours')
);
CREATE INDEX platform_sessions_user_idx ON platform_sessions (user_id);

-- O que impede uma empresa de mudar os próprios dados. O encerramento entra no bloco 4.
CREATE TABLE tenant_blocks (
  tenant_id uuid NOT NULL REFERENCES tenants ON DELETE CASCADE,
  kind text NOT NULL CHECK (kind = 'suspended'),
  reason text NOT NULL CHECK (reason IN ('abuse', 'security', 'court_order', 'other')),
  since timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, kind)
);
ALTER TABLE tenant_blocks ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_blocks FORCE ROW LEVEL SECURITY;

-- A API comum só lê: de dentro da empresa, por quem participa dela e por quem tem um link dela.
CREATE POLICY tenant_blocks_active ON tenant_blocks FOR SELECT TO app_user
  USING (tenant_id = (SELECT app_current_tenant()));
CREATE POLICY tenant_blocks_mine ON tenant_blocks FOR SELECT TO app_user
  USING (tenant_id IN (SELECT tenant_id FROM tenant_memberships
                       WHERE user_id = (SELECT app_current_user_id())));
CREATE POLICY tenant_blocks_by_link ON tenant_blocks FOR SELECT TO app_user
  USING (tenant_id IN (SELECT tenant_id FROM proposals
                       WHERE link_hash = (SELECT app_current_token_hash())));
GRANT SELECT ON tenant_blocks TO app_user;

-- Segunda barreira, além da conferência da API: pega o pedido que já estava em andamento e o que
-- não passa por ela, como o aceite de um convite. O RLS só mostra a empresa do contexto.
CREATE FUNCTION refuse_when_suspended() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF current_user = 'app_user'
     AND EXISTS (SELECT 1 FROM tenant_blocks WHERE kind = 'suspended') THEN
    RAISE EXCEPTION 'a empresa está suspensa' USING ERRCODE = 'MX001';
  END IF;
  RETURN NULL;
END;
$$;
-- Sair da empresa continua possível: apaga o vínculo e cancela os convites de quem sai. Por isso
-- estas duas não conferem DELETE nem revoked_at.
CREATE TRIGGER tenant_memberships_suspended BEFORE INSERT OR UPDATE ON tenant_memberships
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER tenant_invitations_suspended BEFORE INSERT OR UPDATE OF accepted_at
  ON tenant_invitations FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER tenants_suspended BEFORE UPDATE ON tenants
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER subscriptions_suspended BEFORE INSERT OR UPDATE OR DELETE ON subscriptions
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER tenant_logos_suspended BEFORE INSERT OR UPDATE OR DELETE ON tenant_logos
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER customers_suspended BEFORE INSERT OR UPDATE OR DELETE ON customers
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER customer_contacts_suspended BEFORE INSERT OR UPDATE OR DELETE ON customer_contacts
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER catalog_items_suspended BEFORE INSERT OR UPDATE OR DELETE ON catalog_items
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER budget_counters_suspended BEFORE INSERT OR UPDATE OR DELETE ON budget_counters
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER budgets_suspended BEFORE INSERT OR UPDATE OR DELETE ON budgets
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER budget_items_suspended BEFORE INSERT OR UPDATE OR DELETE ON budget_items
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER budget_events_suspended BEFORE INSERT OR UPDATE OR DELETE ON budget_events
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER proposals_suspended BEFORE INSERT OR UPDATE OR DELETE ON proposals
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();
CREATE TRIGGER proposal_events_suspended BEFORE INSERT OR UPDATE OR DELETE ON proposal_events
  FOR EACH STATEMENT EXECUTE FUNCTION refuse_when_suspended();

-- O que a administração alcança, coluna por coluna. app_owner participa de app_admin e herdaria
-- estas regras; a condição sobre current_user mantém o FORCE valendo para ela (ADR-0018).
CREATE POLICY tenants_admin ON tenants FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY memberships_admin ON tenant_memberships FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY invitations_admin ON tenant_invitations FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY customers_admin ON customers FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY proposals_admin ON proposals FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY subscriptions_admin ON subscriptions FOR SELECT TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY subscriptions_admin_change ON subscriptions FOR UPDATE TO app_admin
  USING (current_user = 'app_admin');
CREATE POLICY tenant_blocks_admin ON tenant_blocks TO app_admin
  USING (current_user = 'app_admin' AND kind = 'suspended')
  WITH CHECK (current_user = 'app_admin' AND kind = 'suspended');

GRANT EXECUTE ON FUNCTION current_plan(text, text, date) TO app_admin;
GRANT SELECT ON plans TO app_admin;
GRANT SELECT (id, name, email) ON users TO app_admin;
GRANT SELECT (id, slug, name, created_at) ON tenants TO app_admin;
GRANT SELECT (tenant_id, user_id, role_key) ON tenant_memberships TO app_admin;
-- Só o que basta para contar.
GRANT SELECT (tenant_id, accepted_at, revoked_at, expires_at) ON tenant_invitations TO app_admin;
GRANT SELECT (tenant_id, archived_at) ON customers TO app_admin;
GRANT SELECT (tenant_id, version, sent_at) ON proposals TO app_admin;
GRANT SELECT (tenant_id, plan_key, next_plan_key, next_plan_on),
  UPDATE (plan_key, next_plan_key, next_plan_on) ON subscriptions TO app_admin;
GRANT SELECT, INSERT (tenant_id, kind, reason), UPDATE (reason), DELETE
  ON tenant_blocks TO app_admin;
GRANT SELECT ON platform_admins TO app_admin;
GRANT SELECT, INSERT (token_hash, user_id, session_id),
  UPDATE (token_hash, created_at, last_seen_at, expires_at), DELETE
  ON platform_sessions TO app_admin;

-- Auditoria. Cada ação da administração tem uma linha dela, sem empresa e com quem fez. As três que
-- a empresa pode ver ganham outra, na trilha da empresa, sem o nome, o IP e o navegador.
DROP POLICY audit_insert ON audit_logs;
CREATE POLICY audit_insert ON audit_logs FOR INSERT TO app_user
  WITH CHECK ((tenant_id IS NULL OR tenant_id = (SELECT app_current_tenant()))
              AND NOT starts_with(action, 'platform.'));
CREATE POLICY audit_platform_insert ON audit_logs FOR INSERT TO app_admin
  WITH CHECK (current_user = 'app_admin' AND CASE
    WHEN tenant_id IS NULL THEN starts_with(action, 'platform.')
      -- O comando do servidor não sabe quem o digitou.
      AND (actor_user_id IS NOT NULL
           OR action IN ('platform.admin_granted', 'platform.admin_revoked'))
    ELSE action IN ('platform.plan_changed', 'platform.tenant_suspended',
                    'platform.tenant_reactivated')
      AND actor_user_id IS NULL AND ip_hash IS NULL AND user_agent IS NULL
      AND request_id IS NULL
  END);
CREATE POLICY audit_platform_select ON audit_logs FOR SELECT TO app_admin
  USING (current_user = 'app_admin'
         AND tenant_id IS NULL AND starts_with(action, 'platform.'));
GRANT SELECT (id, tenant_id, actor_user_id, action, entity_type, entity_id, changes, created_at),
  INSERT ON audit_logs TO app_admin;
CREATE INDEX audit_logs_platform_idx ON audit_logs (created_at DESC, id DESC)
  WHERE tenant_id IS NULL AND starts_with(action, 'platform.');
```

`database/migrations/20270101000001_platform.down.sql`:

```sql
-- Quem administra e as suspensões se perdem: uma empresa suspensa volta a funcionar. A auditoria
-- fica.
DROP INDEX audit_logs_platform_idx;
DROP POLICY audit_platform_select ON audit_logs;
DROP POLICY audit_platform_insert ON audit_logs;
DROP POLICY audit_insert ON audit_logs;
CREATE POLICY audit_insert ON audit_logs FOR INSERT TO app_user
  WITH CHECK (tenant_id IS NULL OR tenant_id = (SELECT app_current_tenant()));
DROP POLICY subscriptions_admin_change ON subscriptions;
DROP POLICY subscriptions_admin ON subscriptions;
DROP POLICY proposals_admin ON proposals;
DROP POLICY customers_admin ON customers;
DROP POLICY invitations_admin ON tenant_invitations;
DROP POLICY memberships_admin ON tenant_memberships;
DROP POLICY tenants_admin ON tenants;
-- Leva os gatilhos das 14 tabelas.
DROP FUNCTION refuse_when_suspended() CASCADE;
DROP TABLE tenant_blocks, platform_sessions, platform_admins;
REVOKE EXECUTE ON FUNCTION current_plan(text, text, date) FROM app_admin;
REVOKE ALL ON plans, users, tenants, tenant_memberships, tenant_invitations, customers, proposals,
  subscriptions, audit_logs FROM app_admin;
```

Por que assim:

- **O gatilho pergunta "existe alguma suspensão que eu vejo?",** sem receber o `tenant_id`. Quem limita a resposta à empresa certa é o RLS, com o mesmo contexto que já limita a gravação.
- **O gatilho só olha para `app_user`.** A administração precisa trocar o plano de uma empresa suspensa, e as migrations não podem parar por causa de uma.
- **`audit_logs` não tem o gatilho.** Baixar um PDF e sair da empresa são registrados, e continuam permitidos.
- **Um motivo por suspensão, sem texto livre.** Texto livre acabaria guardando dados de alguém.
- **`app_admin` não escreve datas.** `since` e `expires_at` vêm do banco ao criar, e o teto de 8 horas é um `CHECK`.
- **Sem `NO FORCE`.** Nenhuma linha é copiada, então a armadilha dos blocos 1 e 2 não existe aqui.

## O acesso, passo a passo

`modules/platform/access.rs`, um extrator só, `PlatformAdmin`, que toda rota de `/v1/admin` recebe:

| Situação | Resposta |
|---|---|
| `ADMIN_DATABASE_URL` não definida, ou o banco recusando a conexão | 404. O motivo vai para o log |
| Sem sessão comum, ou com ela vencida | 404 |
| Sessão comum de quem não é administrador | 404 |
| Administrador sem sessão administrativa, ou com ela vencida | 401 `admin-session-required`. O site mostra a tela da senha |
| Administrador com as duas sessões | Entra |

- O 404 é o de `error::not_found`, o mesmo de um endereço inexistente. Um método errado em `/v1/admin` também responde 404, e não 405.
- `GET` e `POST /v1/admin/session` usam a metade do extrator que não exige a sessão administrativa.
- A sessão administrativa só vale junto com a sessão comum que a abriu. O cookie `__Host-admin` sozinho não serve.
- O uso é renovado no máximo uma vez por minuto, como na sessão comum.
- A senha é conferida por `auth::service::verify_password`, hoje privada do arquivo, que passa a ser visível no crate, com os limites do login **e** um próprio: `PLATFORM_PASSWORD`, 5 em 15 minutos por pessoa. Não administrador recebe 404 **antes** de a senha ser olhada.
- Trocar ou redefinir a senha já encerra todas as sessões comuns, e as administrativas somem junto.

### O comando

```text
api admin grant <e-mail>     dá o acesso a uma conta que já existe
api admin revoke <e-mail>    tira, e encerra a administração aberta na hora
api admin list               mostra quem tem, e desde quando
```

Usa `MIGRATION_DATABASE_URL` (`app_owner`). A gravação do acesso é da dona; o registro é feito com `SET LOCAL ROLE app_admin`, na mesma transação, porque a dona não grava na auditoria. O registro diz de quem é o acesso, mas não quem digitou o comando: o servidor não sabe.

## A suspensão, em três lugares

1. **`Authorized`**, depois da permissão: se a empresa está suspensa e o método não é `GET`, 403 `tenant-suspended`. `Access` ganha `const WHEN_SUSPENDED: bool = false`, e só o acesso novo de `POST /leave` o muda. `Membership` passa a trazer a suspensão, lida na mesma consulta.
2. **`ProposalLinkTx::begin`**, o ponto único dos links: a consulta não acha a proposta de uma empresa suspensa. Abrir, marcar como vista, responder, PDF e logo recebem `InvalidLink`.
3. **O gatilho**, para o que passou pelos dois. `From<sqlx::Error>` traduz `MX001` em `TenantSuspended`. No link, ele vira `InvalidLink`; no convite, `tenant-unavailable`.

`GET /v1/t/{slug}` ganha `suspension: { since, reason } | null`, e `permissions` deixa de trazer as que só servem para mudar. Ficam `members.read`, `audit.read` e `tenant.update`, que abre a página de Configurações. Assim os botões somem em todas as telas que já olham `permissions`, sem mexer em cada uma. Na de Configurações, os formulários olham `suspension`.

## Contrato de erros

| Status | `type` | Quando | O que a pessoa lê |
|---|---|---|---|
| 404 | `not-found` | Qualquer `/v1/admin` para quem não é administrador | "Página não encontrada", a de sempre |
| 401 | `admin-session-required` | Administrador sem a sessão administrativa | A tela da senha |
| 401 | `invalid-credentials` | Senha errada | "Senha incorreta." |
| 429 | `rate-limited` | Sexta senha errada em 15 minutos | O texto que já existe, com o tempo de espera |
| 403 | `tenant-suspended` | Mudar algo numa empresa suspensa | "A empresa está suspensa. Dá para ler e baixar, mas não para mudar." |
| 409 | `tenant-unavailable` | Aceitar convite de empresa suspensa | "Não é possível entrar nesta empresa agora. Fale com quem convidou você: este convite continua valendo até vencer." |
| 422 | `validation`, campo `plan` ou `reason`: `unknown` | Fora da lista | "Escolha um plano da lista." · "Escolha um motivo da lista." |

## Arquivos

| Onde | O quê |
|---|---|
| `database/migrations/20270101000001_platform.{up,down}.sql` | A migration acima |
| `apps/api/src/modules/platform/{mod,access,session,routes,service,repo,dto,command}.rs` | O módulo novo |
| `apps/api/src/shared/{config,error,rate_limit}.rs`, `shared/audit/action.rs`, `app.rs`, `cli.rs`, `main.rs`, `openapi.rs` | Configuração, erros, ações, conexão, comando |
| `apps/api/src/modules/tenants/{access,context,routes,proposal_link}.rs`, `invitations/acceptance.rs`, `proposals/public.rs`, `members/routes.rs` | A suspensão |
| `apps/web/src/routes/admin/**`, `src/lib/features/platform/**`, `src/lib/server/api/{proxy,client}.ts`, `src/lib/server/auth/cookie.ts`, `src/hooks.server.ts` | A administração no site |
| `apps/web/src/routes/(app)/t/[slug=slug]/+layout.svelte`, `configuracoes/+page.svelte`, `src/lib/features/tenants/SuspendedNotice.svelte`, `src/lib/features/audit/audit.ts`, `src/lib/api/problem.ts` | A empresa suspensa no site |
| `.env.example`, `scripts/api.ps1`, `apps/web/scripts/e2e-api.ts`, `.github/workflows/ci.yml` | Configuração e testes |

---

### Task 1: As tabelas, os privilégios e o gatilho

**Files:**

- Create: as duas migrations; `apps/api/tests/api/platform_schema.rs`
- Modify: `apps/api/tests/api/{main,tenant_isolation,identity_schema}.rs`, `tests/api/common/mod.rs` (uma conexão como `app_admin`, igual a `app_pool`)

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `app_admin_so_alcanca_estas_colunas` | Percorre **todas as tabelas e colunas** do catálogo e compara leitura e escrita com a lista deste plano. Coluna ou tabela nova sem decisão falha |
| `app_admin_nao_le_negocios_nem_senhas` | Os `SELECT` recusados do ensaio, de verdade, e não pelo catálogo |
| `app_admin_so_grava_o_que_e_dele` | Bloqueio de outro tipo, motivo fora da lista, data, conceder acesso, mudar empresa: recusados |
| `a_dona_continua_sem_ver_as_empresas` | `app_owner` lê zero linhas em toda tabela de empresa |
| `auditoria_da_plataforma_tem_dono` | As combinações do ensaio, entre papel, empresa, autor e ação |
| `empresa_nao_le_o_registro_da_administracao` | Nem `tenant_viewed`, nem a linha com o nome |
| `toda_tabela_de_empresa_recusa_quando_suspensa` | Lista pelo catálogo as tabelas com `tenant_id` em que `app_user` grava: cada uma tem o gatilho, fora `audit_logs`, `tenant_blocks` |
| `suspensa_recusa_cada_gravacao`, `suspensa_deixa_sair`, `a_outra_empresa_nao_sente` | O ensaio da suspensão |
| `sessao_some_com_a_comum_e_com_o_acesso` | As duas cascatas |
| `empresa_so_le_a_propria_suspensao` | O isolamento de `tenant_blocks`. Fica fora de `CASES`: quem grava é só a administração, e uma empresa suspensa faria os outros casos falharem por outro motivo |
| `link_so_mostra_a_suspensao_da_propria_proposta` | A regra que serve à consulta do link |

- [x] **Step 2: Ver falhar. Step 3: Implementar. Step 4: Ver passar,** e a suíte inteira. **Step 5: Commit** `feat(db): administração da plataforma e suspensão`

### Task 2: A configuração, as ações e o comando

**Files:** `shared/config.rs`, `shared/audit/action.rs`, `modules/platform/{mod,command}.rs`, `cli.rs`, `main.rs`, `scripts/api.ps1`, `.env.example`; Create: `tests/api/platform_command.rs`

**Interfaces:**

- `Config.admin_database_url: Option<Secret>`; `AppState.admin: Option<PgPool>`, com 2 conexões
- `PlatformAction` (8 ações: `admin_granted`, `admin_revoked`, `login`, `login_failed`, `tenant_viewed`, `plan_changed`, `tenant_suspended`, `tenant_reactivated`). As três últimas entram no assunto "Empresa" do filtro da auditoria
- `platform::audit::record`, para a linha da administração, e `record_for_tenant`, para a da empresa. **Só `audit.rs` grava em `audit_logs`**, e o teste `so_um_lugar_grava_a_auditoria` continua valendo

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `producao_recusa_a_administracao` | `ADMIN_DATABASE_URL` com `API_ENV=production`: a API não inicia, e a mensagem diz que falta o segundo fator |
| `administracao_so_com_a_role_dela` | URL com `app_user` ou `app_owner`: não inicia |
| `sem_a_configuracao_a_api_inicia` | E nada mais muda |
| `banco_da_administracao_fora_do_ar_nao_derruba_a_api` | A API inicia e registra o erro no log. A área responde 404 a todos, porque não dá para conferir quem é administrador |
| `comando_da_e_tira` | Dar, repetir, listar, tirar, repetir; um registro por mudança real |
| `comando_pede_conta_existente` | E-mail sem conta: erro claro, nada gravado |
| `tirar_encerra_a_sessao_aberta` | A próxima chamada recebe 404 |
| `sem_registro_nao_ha_acesso` | Com a auditoria quebrada, o comando falha e nada muda |
| `chaves_como_no_banco`, `todo_assunto_tem_acoes` | Atualizados: 58 ações |

- [x] **Step 2 a 4.** **Step 5: Commit** `feat(api): comando e configuração da administração`

### Task 3: Entrar na administração

**Files:** `modules/platform/{access,session,routes,dto}.rs`, `shared/{error,rate_limit}.rs`, `openapi.rs`; Create: `tests/api/platform_access.rs`; Modify: `tests/api/access.rs`

**Interfaces:** `GET`, `POST {password}` e `DELETE /v1/admin/session`; `x-access: platform` no OpenAPI.

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `toda_rota_da_administracao_e_404_para_os_outros` | Percorre o OpenAPI: cada rota `/v1/admin`, com cada método, para anônimo, para membro e para Dono. Status, corpo e cabeçalhos iguais aos de `/v1/nao-existe` |
| `nenhuma_rota_concede_o_acesso` | `platform_admins` igual depois de chamar todas as rotas, como administrador |
| `toda_rota_do_platform_declara_o_acesso` | `x-access: platform` em todas, e em nenhuma outra |
| `sessao_comum_nao_abre_a_administracao` | Administrador sem a senha: 401 em todas, menos na da sessão |
| `cookie_sozinho_nao_serve` | `__Host-admin` sem a sessão comum, ou com a de outra pessoa: 404 ou 401 |
| `vence_em_30_minutos_e_em_8_horas` | Com as datas empurradas no banco; uso contínuo não passa de 8 horas |
| `sair_trocar_a_senha_e_redefinir_encerram` | Os três caminhos |
| `cinco_senhas_erradas` | A sexta é recusada; o registro tem `login_failed`; a certa devolve o limite |
| `entrar_e_registrado_ou_nao_entra` | Com a auditoria quebrada, nenhuma sessão nasce |

- [x] **Step 2 a 4.** **Step 5: Commit** `feat(api): sessão própria da administração`

### Task 4: Ver as empresas e trocar o plano

**Files:** `modules/platform/{routes,service,repo,dto}.rs`; Create: `tests/api/platform_tenants.rs`

**Interfaces:**

- `GET /v1/admin/tenants?q&plan&state&page`: 25 por página, mais novas primeiro. `q` procura no nome, no endereço e no e-mail dos Donos. `state`: `active` ou `suspended`
- Cada empresa: `slug`, `name`, `created_at`, `plan`, `next_plan`, uso e limite de cada recurso, `suspension`, `owners: [{ name, email }]`
- `GET /v1/admin/tenants/{slug}`: a mesma empresa. **Registra a abertura antes de responder**
- `PUT /v1/admin/tenants/{slug}/plan` `{plan}`: 200 com a empresa
- `GET /v1/admin/audit?page`: quando, quem, o quê e em que empresa

A consulta da lista escolhe os 25 primeiro e só então conta e busca os Donos. A contagem usa as mesmas regras de `billing/repo.rs`, e um teste compara os dois números. A troca de plano trava a linha de `subscriptions`, como a do Dono.

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `lista_mostra_so_o_combinado` | O JSON inteiro, campo por campo, sem `id`, `tenant_id` nem `user_id` |
| `uso_igual_ao_que_o_dono_ve` | Com convite vencido, cliente arquivado e versão 2 |
| `busca_filtros_e_paginas` | Cada um e combinados; acentos; `%` e `_` digitados valem como texto |
| `so_os_donos_aparecem` | Dois Donos, um Administrador e um Vendas |
| `abrir_a_empresa_e_registrado` | E a empresa não vê esse registro |
| `troca_vale_na_hora_e_apaga_a_marcada` | Subir e descer; pedir o atual não registra |
| `troca_concorrente_com_o_dono` | Os dois ao mesmo tempo: uma ordem ou outra, nunca metade |
| `empresa_ve_moxeva_sem_nome` | A troca na auditoria da empresa, sem quem fez, IP nem navegador |
| `auditoria_quebrada_nada_acontece` | Abrir, trocar, suspender e reativar, um por um |

- [x] **Step 2 a 4.** **Step 5: Commit** `feat(api): empresas, plano e registros da administração`

### Task 5: Suspender e reativar

**Files:** os da seção [A suspensão](#a-suspensão-em-três-lugares) e `modules/platform/{routes,service,repo}.rs`; Create: `tests/api/suspension.rs`

**Interfaces:** `PUT /v1/admin/tenants/{slug}/suspension` `{reason}` e `DELETE`, 204. Suspender de novo com outro motivo só troca o motivo, e a data não muda.

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `suspensa_nao_muda_nada_por_rota_nenhuma` | Percorre o OpenAPI: toda rota de empresa que não é `GET`, como Dono, com corpo válido, responde 403 `tenant-suspended`. A única exceção é `/leave`. **Rota nova entra sozinha** |
| `suspensa_continua_lendo` | Toda rota `GET`, com cada função, responde como antes, PDFs incluídos |
| `quem_nao_participa_continua_sem_saber` | 404, e não 403 |
| `pedido_no_meio_do_caminho` | A suspensão chega entre a conferência e a gravação: 403, e nada gravado |
| `links_param_e_voltam` | Abrir, vista, aprovar, recusar, PDF e logo: igual ao link que não vale. Depois de reativar, o mesmo link abre |
| `convite_espera` | Com conta e criando a conta: `tenant-unavailable`, nenhuma conta criada pela metade, e o convite vale depois |
| `sair_da_empresa` | Funciona suspensa, e é registrado |
| `suspensao_nao_vaza_para_outra_empresa` | A mesma pessoa, em duas empresas |
| `quem_tambem_esta_numa_suspensa_segue_na_outra` | Acrescentado na aprovação. Participa de uma suspensa e de uma normal: grava na normal, cria uma empresa nova e aceita um convite de outra. `tenant_blocks_mine` mostra as suspensões de todas as empresas dela, e o gatilho pergunta se vê alguma |
| `detalhes_da_empresa_suspensa` | `suspension` e as permissões que ficam |
| `pedido_judicial_nao_e_mostrado` | [Escolha 1](#escolhas): `reason` nulo para a empresa, e a linha da auditoria dela sem o motivo. O registro da administração o guarda |

- [x] **Step 2 a 4.** **Step 5: Commit** `feat(api): suspender e reativar empresa`

### Task 6: As telas da administração

**Files:** `src/routes/admin/{+layout.server.ts,+layout.svelte,+page.server.ts,+page.svelte}`, `admin/entrar`, `admin/empresas/[slug=slug]`, `admin/registros`; `lib/features/platform/*`; `lib/server/api/{client,proxy}.ts`; `lib/server/auth/cookie.ts`; `hooks.server.ts`

| Tela | Conteúdo |
|---|---|
| `/admin/entrar` | "Administração do Moxeva", o e-mail da conta aberta e a senha |
| `/admin` | Busca, filtros de plano e situação, e as empresas: nome, endereço, criação, plano, uso e situação. Em 375 px, vira uma lista de blocos |
| `/admin/empresas/[slug]` | Os Donos, o uso, trocar plano, suspender e reativar. Suspender mostra antes o que acontece e pede para digitar o endereço da empresa |
| `/admin/registros` | Quando, quem, o quê, em qual empresa |

- Cabeçalho próprio, com "Administração do Moxeva" e "Sair da administração", que não sai da conta.
- **O 404 é a página de erro da raiz.** Nada em `/admin` tem uma página de erro própria.
- `adminApiFor` é o único lugar que envia o cookie `__Host-admin`. `apiFor` continua enviando só o da sessão comum. `relayAdminCookie` fixa os atributos: `HttpOnly`, `Secure`, `SameSite=Strict`, `Path=/`.
- O proxy recusa `/v1/admin` **depois** de decodificar e normalizar o caminho, com o mesmo 404, e nunca repassa o cookie `__Host-admin`.
- `Cache-Control: no-store` em tudo, e `data-sveltekit-preload-data="false"` no layout.

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| `proxy` | `/api/v1/admin` e as formas disfarçadas do [foco da revisão](#foco-da-revisão): 404, e a API não é chamada |
| `load` de cada página | 404 vira a página raiz; 401 leva a `/admin/entrar`, e volta para onde a pessoa ia |
| `cookie` | Só o da administração passa por `relayAdminCookie`, com os atributos daqui |
| `sem carregar antes do clique` | Nenhum link da administração herda o `hover` |
| Telas | Vazia, com filtro sem resultado, suspensa, acima do limite; erro no motivo e no endereço digitado |

- [x] **Step 2 a 4.** **Step 5: Commit** `feat(web): administração do Moxeva`

### Task 7: A empresa suspensa no site

**Files:** `lib/features/tenants/SuspendedNotice.svelte`, `(app)/t/[slug=slug]/+layout.svelte`, `configuracoes/+page.svelte`, `(app)/empresas/+page.svelte`, `lib/features/audit/audit.ts`, `lib/api/problem.ts`, `convite`

- A faixa: "**Esta empresa está suspensa desde 12/01/2027.** Motivo: uso indevido. Vocês continuam lendo e baixando tudo, mas não podem mudar nada, e os links de propostas não abrem. Para resolver, fale com a equipe do Moxeva."
- Os motivos na tela: uso indevido, segurança, outro motivo. Pedido judicial segue a [escolha 1](#escolhas).
- Na lista de empresas, a palavra "Suspensa" ao lado do nome, e não só uma cor.
- Na auditoria da empresa: "Moxeva mudou o plano de Grátis para Equipe", "Moxeva suspendeu a empresa", "Moxeva reativou a empresa".

- [x] **Step 1: Testes que falham**

| Teste | Verificação |
|---|---|
| Faixa | Em todas as páginas da empresa, e em nenhuma das outras; texto de cada motivo |
| Botões | Nenhum formulário de mudança em nenhuma tela, com a função Dono |
| Aba aberta antes da suspensão | O envio é recusado com o texto certo, e o que foi digitado fica |
| `toda ação tem frase` | O teste que já existe cobre as ações novas |
| Convite e link | Os textos da tabela do começo deste plano |

- [x] **Step 2 a 4.** **Step 5: Commit** `feat(web): aviso de empresa suspensa`

### Task 8: Ponta a ponta, medidas e o computador de desenvolvimento

**Files:** Create: `apps/web/tests/accounts/platform.e2e.ts`; Modify: `apps/web/tests/accounts/a11y.e2e.ts`, `apps/web/scripts/e2e-api.ts`, `.github/workflows/ci.yml`, `docs/security/security-test-results.md`

- [x] **Step 1, antes de aplicar no banco de desenvolvimento** (feito em 2026-12-31, [como foi](etapa-6-bloco-3-decisoes-e-pendencias.md#conferência-manual))**:** [os passos abaixo](#no-computador-de-desenvolvimento).
- [x] **Step 2: Cenários que falham primeiro**

| Cenário | Verificação |
|---|---|
| "Quem não é" | `/admin` e as páginas dela, sem conta e como Dono: a mesma página de um endereço inventado |
| "Do comando à tela" | Dar o acesso, entrar com a senha, achar a empresa pelo e-mail do Dono, trocar o plano; o Dono vê o plano novo e "Moxeva" na auditoria |
| "Suspender e reativar" | Em três navegadores: administração, Dono e cliente com o link aberto |
| "Tirar o acesso" | Com a tela aberta, o clique seguinte cai na página não encontrada |
| "Sem JavaScript" | Entrar, trocar o plano, suspender e reativar |
| Acessibilidade | As quatro telas e a faixa: dois temas, 375 px e computador, só com o teclado |

- [x] **Step 3: Ver passar** as suítes inteiras: `cargo test --workspace`, Vitest, `tests/accounts` e `tests/e2e`.
- [x] **Step 4: Medir**, num banco descartável com mil empresas: a lista, a busca, os registros e o custo do gatilho, também com `force_generic_plan`. **Se a lista passar de 100 ms, parar e reavaliar.**
- [x] **Step 5: Quebrar de propósito, uma por vez,** e ver um teste falhar: `current_user` numa regra; uma coluna a mais no `GRANT`; o gatilho de uma tabela; a conferência no `Authorized`; a do link; a tradução de `MX001`; o 404 trocado por 401; os 30 minutos; as 8 horas; a cascata da sessão; o registro da abertura; o nome na linha da empresa; a recusa em produção; a recusa do proxy; o carregamento antes do clique.
- [x] **Step 6: Commit** `test: administração e suspensão de ponta a ponta`

#### No computador de desenvolvimento

Windows, com conferência manual. **Nenhum passo usa a senha do `postgres`.** O banco chamado `postgres`, que aparece abaixo, é só um lugar para se conectar enquanto o banco `app` é copiado; quem se conecta é o `app_owner`.

**0. Preparar o terminal,** na pasta do projeto. Carrega o `.env` sem mostrar as senhas:

```powershell
. .\scripts\dev-env.ps1
$bin   = (Get-ChildItem 'C:\Program Files\PostgreSQL\*\bin\psql.exe' | Sort-Object FullName -Descending | Select-Object -First 1).DirectoryName
$app   = $env:MIGRATION_DATABASE_URL
$outro = $app -replace '/app$', '/postgres'
$pasta = New-Item -ItemType Directory -Force "$HOME\moxeva-conferencia"
```

**1. Conferir se o `app_admin` entra,** com a senha de `APP_ADMIN_PASSWORD`, digitada quando o comando pedir:

```powershell
& "$bin\psql.exe" -h localhost -U app_admin -d app -W -c "SELECT current_user"
```

- Entrou: seguir.
- Recusou: a senha do `.env` não é a que foi usada ao criar o banco. Só o `postgres` pode trocá-la. **Continuar sem ligar a administração** (pular o passo 6). O resto do bloco funciona, e nada se perde.

**2. Parar a API e o site,** e fechar qualquer programa ligado ao banco.

**3. Contar.** Salvar como `conta.sql` em `$pasta`, que fica fora do projeto. Desliga o `FORCE` só dentro de uma transação, que é desfeita no fim:

```sql
\set ON_ERROR_STOP 1
\set QUIET 1
SET client_min_messages = warning;
BEGIN;
SELECT format('ALTER TABLE public.%I NO FORCE ROW LEVEL SECURITY', relname) FROM pg_class
 WHERE relnamespace = 'public'::regnamespace AND relkind = 'r' AND relforcerowsecurity \gexec
SELECT format('SELECT %L, count(*), md5(coalesce(string_agg(md5(t::text), '''' ORDER BY md5(t::text)), '''')) FROM public.%I t', relname, relname)
 FROM pg_class WHERE relnamespace = 'public'::regnamespace AND relkind = 'r' ORDER BY relname \gexec
ROLLBACK;
```

```powershell
& "$bin\psql.exe" $app -At -F ' ' -f "$pasta\conta.sql" -o "$pasta\antes.txt"
```

**4. Copiar o banco,** e conferir a cópia:

```powershell
& "$bin\psql.exe" $outro -c "CREATE DATABASE app_antes_do_bloco_3 TEMPLATE app"
& "$bin\psql.exe" ($app -replace '/app$', '/app_antes_do_bloco_3') -At -F ' ' -f "$pasta\conta.sql" -o "$pasta\copia.txt"
Compare-Object (Get-Content "$pasta\antes.txt") (Get-Content "$pasta\copia.txt")
```

Sem resposta, está igual. "Being accessed by other users" quer dizer que algo ainda está ligado ao banco: voltar ao passo 2. Fazer uma **segunda** cópia, `app_ensaio_do_bloco_3`, para ensaiar nela a migration e o `.down.sql`. A primeira não se toca.

A cópia fica no mesmo disco: protege de um erro na migration, não de um disco quebrado. Para guardar também um arquivo, `pg_dump` de outra cópia com o `FORCE` desligado; ao restaurar, é preciso religá-lo.

**5. Atualizar e contar de novo:**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 migrate
& "$bin\psql.exe" $app -At -F ' ' -f "$pasta\conta.sql" -o "$pasta\depois.txt"
Compare-Object (Get-Content "$pasta\antes.txt") (Get-Content "$pasta\depois.txt")
```

Esperado: só `platform_admins`, `platform_sessions` e `tenant_blocks`, vazias, e o registro das migrations. Qualquer outra diferença: parar e desfazer.

**6. Ligar a administração.** Uma linha nova no `.env`, com a mesma senha de `APP_ADMIN_PASSWORD`:

```text
ADMIN_DATABASE_URL=postgres://app_admin:SENHA@localhost:5432/app
```

Se a senha tiver símbolos, eles são escritos em código: `@` vira `%40`, `/` vira `%2F`, `#` vira `%23`, `%` vira `%25`. **Nada mais muda no `.env`,** e `API_ENV` não pode ser `production`. O `compose.yaml` roda como produção e não recebe esta linha: no Docker, a área não existe.

**7. Receber o acesso.** A conta precisa já existir no Moxeva deste computador:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 admin grant EMAIL-DA-CONTA
```

Subir a API e o site, entrar na conta, abrir `/admin` e digitar a senha de novo.

**8. Experimentar** com a empresa da conta de demonstração, e não com uma de verdade: suspender, olhar a faixa e um link, reativar, ver os registros.

**Como retirar o acesso e como desfazer,** do mais leve ao mais pesado:

| Para | Fazer |
|---|---|
| Tirar o acesso de alguém | `api.ps1 admin revoke EMAIL-DA-CONTA`. Vale na hora |
| Desligar a área inteira | Apagar a linha `ADMIN_DATABASE_URL` do `.env` e reiniciar a API. **As suspensões continuam valendo:** reativar antes, se houver alguma |
| Voltar o código | O código anterior funciona com o banco novo. Reativar antes as empresas suspensas: ele não conhece a suspensão e mostraria "Erro interno" ao gravar |
| Desfazer a migration | `psql $app -1 -v ON_ERROR_STOP=1 -f database\migrations\20270101000001_platform.down.sql -c "DELETE FROM _sqlx_migrations WHERE version = 20270101000001"`. Empresas suspensas voltam ao normal, e quem administrava perde o acesso |
| Voltar tudo à cópia | Com a API e o site parados, conectado ao `$outro`: `ALTER DATABASE app RENAME TO app_com_problema`, e depois `ALTER DATABASE app_antes_do_bloco_3 RENAME TO app`. **Perde-se o que foi feito depois da cópia** |

A cópia só é apagada depois da conferência.

### Task 9: Documentação, revisão e fechamento

- [x] **Step 1:** Marcar os critérios do bloco 3 na especificação, cada um com o arquivo que o prova.
- [x] **Step 2:** Atualizar `modelo-de-dados.md` (três tabelas, o gatilho e o que `app_admin` alcança), `security-architecture.md`, `threat-model.md` (3.5, link e convite de empresa suspensa), `security-checklist.md`, `security-test-results.md`, `docs/api/openapi.json` e o README. A ADR-0008 não se edita: a 0020 já diz o que muda nela. A ADR-0020 passa a "aceita" quando este plano for aprovado.
- [x] **Step 3:** Pôr na lista da Etapa 7: segundo fator para a administração, e só então tirar a recusa de `API_ENV=production`.
- [x] **Step 4:** Revisão independente da ramificação inteira, com o [foco da revisão](#foco-da-revisão). Corrigir o que for importante, cada item com um teste que falhava antes.
- [x] **Step 5:** Relatório em português simples: o que foi feito, o que não foi verificado e cada decisão com o custo de mudar.
- [x] **Step 6: Commit** `docs: administração do Moxeva`

## Critérios de pronto e onde cada um é provado

| Critério da especificação | Tarefa | Prova |
|---|---|---|
| Nenhuma rota concede o acesso; só o comando | 2, 3 | `nenhuma_rota_concede_o_acesso`, `comando_da_e_tira`; no banco, `app_admin_so_grava_o_que_e_dele` |
| Todas as `/v1/admin` dão 404 a quem não é administrador, e o proxy não chega a elas | 3, 6 | `toda_rota_da_administracao_e_404_para_os_outros`, teste do `proxy` |
| A sessão comum não abre a administração; a dela vence em 30 min e 8 h | 3 | `sessao_comum_nao_abre_a_administracao`, `vence_em_30_minutos_e_em_8_horas` |
| `app_admin` não lê cliente, valor, proposta nem senha, em todas as tabelas | 1 | `app_admin_so_alcanca_estas_colunas`, `app_admin_nao_le_negocios_nem_senhas` |
| Com a auditoria quebrada, nenhuma ação acontece | 2, 3, 4 | `sem_registro_nao_ha_acesso`, `entrar_e_registrado_ou_nao_entra`, `auditoria_quebrada_nada_acontece` |
| Empresa suspensa não muda nada por rota nenhuma, e os links param | 1, 5 | `suspensa_nao_muda_nada_por_rota_nenhuma`, `toda_tabela_de_empresa_recusa_quando_suspensa`, `links_param_e_voltam` |
| Lista em até 100 ms com mil empresas | 8 | Medidas em `security-test-results.md` |

## Fora deste bloco

Segundo fator de login e a administração na internet (Etapa 7). Encerrar e excluir empresa, e os prazos de guarda (bloco 4). Exportar em planilhas (bloco 5). Suspender uma pessoa. Avisar por e-mail. Entrar na conta de alguém para ajudar. Ver ou mudar dados de uma empresa. Dar o acesso por uma tela. Níveis diferentes de administrador. Anotações sobre uma empresa. Gráficos e totais da plataforma.

## Escolhas

O que a administração vê e faz, a empresa suspensa poder ler e baixar, e a exigência do segundo fator **já foram aprovados em 2026-12-29**. As recomendações destas cinco foram **aprovadas em 2026-12-31**. Da mais cara para a mais barata de mudar depois.

**1. O motivo "pedido judicial".** Toda a equipe da empresa vê o motivo da suspensão, como já foi aprovado. Nesse caso também?
- *Para quem usa:* mostrar deixa claro o que houve, mas pode revelar algo que não deveria ser contado. Não mostrar obriga a pessoa a perguntar.
- *Aprovado em 2026-12-31:* não mostrar. A faixa e a auditoria da empresa dizem que ela está suspensa e "Para saber o motivo, fale com a equipe do Moxeva". Os outros motivos aparecem. O que você pode ou deve contar é pergunta para um advogado, e entrou na lista da especificação.
- *Mudar depois:* passar a mostrar é barato. O que já foi mostrado não dá para esconder.

**2. O plano trocado pela administração.** O Dono da empresa pode trocá-lo de novo em seguida, ou fica travado?
- *Para quem usa:* sem trava, se você descer uma empresa para o Grátis, o Dono pode voltar ao Equipe com um clique, porque nada é cobrado.
- *Aprovado em 2026-12-31:* sem trava. A troca serve para ajudar uma empresa, não para punir. Para impedir, existe a suspensão. Com cobrança de verdade, isso muda de figura.
- *Mudar depois:* médio. Pede uma coluna no banco, uma recusa e um aviso na página do plano.

**3. Como você chega à administração.** Um item no seu menu, ou só digitando o endereço `/admin`?
- *Para quem usa:* só você notaria a diferença.
- *Aprovado em 2026-12-31:* só o endereço, que você pode salvar nos favoritos. Assim, nenhuma tela comum precisa saber quem é administrador.
- *Mudar depois:* barato a médio. É um item no menu, mais uma informação que hoje a API comum nem consegue ler.

**4. Com quem a empresa suspensa fala.** O Moxeva ainda não tem um e-mail de atendimento.
- *Para quem usa:* sem um contato, a pessoa lê "fale com a equipe do Moxeva" e pode não saber como.
- *Aprovado em 2026-12-31:* deixar o texto assim por enquanto, já que não há clientes na internet, e pôr um e-mail de atendimento antes de haver. Se você já tiver um, basta dizer.
- *Mudar depois:* barato. É um texto.

**5. Quem recebe o acesso, e quando.** O bloco pode ficar pronto e desligado, ou ligado no computador de desenvolvimento.
- *Para quem usa:* nada muda para as empresas em nenhum dos casos.
- *Aprovado em 2026-12-31:* só uma conta, no computador de desenvolvimento, no dia da conferência, para experimentar com a empresa de demonstração.
- *Mudar depois:* barato. É um comando para dar, um para tirar e uma linha para desligar tudo.
