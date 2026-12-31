# Modelo de dados

Tabelas que existem hoje, depois do bloco 3 da Etapa 6 (administração do Moxeva e suspensão). A fonte da verdade são as migrations em [`database/migrations`](../../database/migrations).

```mermaid
erDiagram
    users ||--o{ user_sessions : "abre"
    users ||--o{ auth_tokens : "recupera a senha com"
    users ||--o{ tenant_memberships : "participa por"
    tenants ||--o{ tenant_memberships : "tem"
    tenants ||--o{ tenant_invitations : "convida por"
    users ||--o{ tenant_invitations : "envia"
    roles ||--o{ tenant_memberships : "define a função em"
    roles ||--o{ tenant_invitations : "é oferecida em"
    roles ||--o{ role_permissions : "permite"
    permissions ||--o{ role_permissions : "é dada por"
    tenants |o--o{ users : "foi a última aberta por"
    tenants ||--o| tenant_logos : "assina com"
    tenants ||--|| subscriptions : "tem o plano em"
    plans ||--o{ subscriptions : "vale, ou vai valer, em"
    tenants ||--o| tenant_blocks : "está suspensa por"
    users ||--o| platform_admins : "administra o Moxeva por"
    platform_admins ||--o{ platform_sessions : "abre"
    user_sessions ||--o| platform_sessions : "sustenta"
    tenants ||--o{ customers : "atende"
    customers ||--o{ customer_contacts : "fala por"
    tenants ||--o{ catalog_items : "vende"
    tenants ||--o| budget_counters : "numera por"
    customers ||--o{ budgets : "recebe"
    users |o--o{ budgets : "criou"
    budgets ||--o{ budget_items : "é feito de"
    budgets ||--o{ budget_events : "tem na história"
    catalog_items |o--o{ budget_items : "foi copiado para"
    budgets ||--o{ proposals : "é enviado em"
    users |o--o{ proposals : "criou e enviou"
    proposals ||--o{ proposal_events : "tem na história"

    users {
        uuid id PK
        citext email UK
        text name
        text password_hash "Argon2id"
        timestamptz password_changed_at
        uuid last_tenant_id FK "pode ser nulo"
    }
    user_sessions {
        uuid id PK
        uuid user_id FK
        bytea token_hash UK "nunca o token"
        timestamptz last_seen_at
        timestamptz idle_expires_at
        timestamptz absolute_expires_at
        inet ip
        text user_agent
    }
    auth_tokens {
        uuid id PK
        text purpose "signup ou password_reset"
        citext email "só no cadastro"
        uuid user_id FK "só na recuperação"
        bytea token_hash UK
        timestamptz expires_at
        timestamptz used_at
    }
    tenants {
        uuid id PK
        text slug UK "não muda"
        text name
        text legal_name "sai na proposta, como os seguintes"
        text document "CPF ou CNPJ"
        citext email
        text phone
        jsonb address
        text proposal_terms "condições da primeira versão"
    }
    tenant_memberships {
        uuid id PK
        uuid tenant_id FK "único com user_id"
        uuid user_id FK
        text role_key FK
    }
    tenant_invitations {
        uuid id PK
        uuid tenant_id FK "um em aberto por email"
        citext email
        text role_key FK
        bytea token_hash UK "nunca o link"
        uuid invited_by FK
        timestamptz expires_at
        timestamptz accepted_at
        timestamptz revoked_at
    }
    customers {
        uuid id PK "único com tenant_id"
        uuid tenant_id FK
        text kind "person ou company"
        text name
        text document "CPF ou CNPJ, único na empresa"
        citext email
        text phone "como foi digitado"
        jsonb address
        text notes "só a equipe vê"
        text search_text "sem acento, preenchido pela API"
        timestamptz archived_at
        integer revision "sobe a cada edição"
    }
    customer_contacts {
        uuid id PK
        uuid tenant_id FK "com customer_id"
        uuid customer_id FK
        text name
        text role
        citext email
        text phone
    }
    catalog_items {
        uuid id PK "único com tenant_id"
        uuid tenant_id FK
        text kind "product ou service"
        text code "único na empresa"
        text name
        text description
        text unit
        numeric unit_price "14 dígitos, 2 casas"
        text search_text
        timestamptz archived_at
        integer revision
    }
    budget_counters {
        uuid tenant_id PK, FK
        integer last_number "só cresce"
    }
    budgets {
        uuid id PK "único com tenant_id"
        uuid tenant_id FK "com customer_id"
        integer number "único na empresa, não muda"
        uuid customer_id FK
        text title
        text notes
        date valid_until
        text discount_kind "percent ou amount"
        numeric discount_value
        numeric subtotal "14 dígitos, 2 casas"
        numeric discount_total
        numeric total "subtotal menos desconto"
        text search_text
        timestamptz archived_at
        uuid created_by FK "nulo se a conta sumiu"
        integer revision
    }
    budget_items {
        uuid id PK
        uuid tenant_id FK "com budget_id e catalog_item_id"
        uuid budget_id FK
        smallint position "1 a 200, única no orçamento"
        uuid catalog_item_id FK "nulo no item avulso"
        text name
        text description
        text unit
        numeric quantity "12 dígitos, 3 casas"
        numeric unit_price
        text discount_kind
        numeric discount_value
        numeric line_total
    }
    budget_events {
        uuid id PK "o mesmo da auditoria, nos eventos copiados"
        uuid tenant_id FK "com budget_id"
        uuid budget_id FK
        text type "created, updated, archived, restored"
        uuid actor_user_id "sem chave"
        jsonb changes "campos que mudaram e o total"
        timestamptz created_at
    }
    proposals {
        uuid id PK "único com tenant_id"
        uuid tenant_id FK "com budget_id"
        uuid budget_id FK
        smallint version "1 a 20, única no orçamento"
        text status "draft, sent, approved, rejected, expired, canceled"
        text title
        text intro
        text terms
        date valid_until "obrigatória ao enviar"
        jsonb document "o que o cliente recebeu, congelado"
        numeric total "do documento"
        uuid link_id "refaz o link, com a chave da API"
        bytea link_hash UK "nunca o link"
        uuid sent_by FK "nulo se a conta sumiu"
        timestamptz sent_at
        timestamptz first_viewed_at
        timestamptz last_viewed_at
        timestamptz closed_at
        text decision_name "só se o cliente respondeu"
        text decision_note "só a equipe vê"
        uuid created_by FK "nulo se a conta sumiu"
        integer revision
    }
    proposal_events {
        uuid id PK
        uuid tenant_id FK "com proposal_id"
        uuid proposal_id FK
        text type "enviada, vista, respondida, cancelada…"
        uuid actor_user_id "nulo se foi pelo link; sem chave"
        bytea ip_hash
        text user_agent
        timestamptz created_at
    }
    tenant_logos {
        uuid tenant_id PK, FK
        bytea image "PNG feito pela API"
        timestamptz updated_at
    }
    plans {
        text key PK "free, professional ou team"
        text name
        numeric price_monthly "mostrado, nunca cobrado"
        integer max_members
        integer max_customers "ativos"
        integer max_proposals_month "vazio: sem limite"
        smallint position "do menor para o maior"
    }
    subscriptions {
        uuid tenant_id PK, FK
        text plan_key FK
        text next_plan_key FK "troca marcada"
        date next_plan_on "dia 1º, em São Paulo"
        text provider "só simulated"
    }
    tenant_blocks {
        uuid tenant_id PK, FK
        text kind PK "só suspended"
        text reason "abuse, security, court_order ou other"
        timestamptz since
    }
    platform_admins {
        uuid user_id PK, FK
        timestamptz granted_at
    }
    platform_sessions {
        bytea token_hash PK
        uuid user_id FK
        uuid session_id FK, UK "a sessão comum que a abriu"
        timestamptz last_seen_at "vence 30 minutos depois"
        timestamptz expires_at "no máximo 8 horas"
    }
    roles {
        text key PK
        text name
    }
    permissions {
        text key PK
        text description
    }
    role_permissions {
        text role_key PK, FK
        text permission_key PK, FK
    }
    audit_logs {
        uuid id PK
        uuid tenant_id "sem chave estrangeira"
        uuid actor_user_id "sem chave estrangeira"
        text action
        text entity_type
        uuid entity_id
        jsonb changes
        bytea ip_hash
        uuid request_id
        timestamptz created_at
    }
```

O diagrama omite `created_at` e `updated_at` onde só registram a data da linha.

## Isolamento entre empresas

A API entra no banco como `app_user`, que não é dono das tabelas e não pode ignorar o RLS. Cada transação diz em nome de quem age, numa de três variáveis, nunca em duas ao mesmo tempo ([ADR-0018](../decisions/0018-contextos-de-rls.md)):

| Contexto da transação | `tenants` | `tenant_logos` | `tenant_memberships` | `tenant_invitations` | Clientes, contatos, catálogo e as três de orçamentos | `budget_events` | `proposals` | `proposal_events` | `audit_logs` | `subscriptions` | `tenant_blocks` |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Empresa (`app.tenant_id`) | só a própria | só a dela | só os dela | só os dela | só os dela | lê e grava só os dela | só as dela | lê os dela e grava os da equipe | lê e grava só os dela | lê a dela e troca o plano | lê a dela |
| Pessoa (`app.user_id`) | lê as de que participa | nada | lê os próprios vínculos | nada | nada | nada | nada | nada | grava eventos sem empresa | nada | lê as das empresas de que participa |
| Link (`app.token_hash`) | nada | lê só a da empresa daquela proposta, se ela não venceu | nada | lê só o convite daquele link | nada | nada | lê só a daquele link; no prazo, marca como vista e responde | grava só o que essa proposta já diz | grava eventos sem empresa | nada | lê a da empresa daquela proposta |
| Nenhum | nada | nada | nada | nada | nada | nada | nada | nada | grava eventos sem empresa | nada | nada |

Tabelas sem RLS, e por quê:

- **`users`, `user_sessions` e `auth_tokens`** são da pessoa, e não de uma empresa. O login precisa delas antes de existir contexto. Toda consulta filtra pela pessoa ou pelo hash do token.
- **`roles`, `permissions`, `role_permissions` e `plans`** são catálogos iguais para todos, e `app_user` só pode lê-los.
- **`platform_admins` e `platform_sessions`** são só da administração, e `app_user` não tem privilégio nenhum nelas.

### A administração do Moxeva

A área `/admin` entra no banco como `app_admin`, por uma conexão própria, e não abre nenhum desses contextos ([ADR-0020](../decisions/0020-administracao-com-acesso-minimo.md)). As regras dela atravessam as empresas; o que a contém são os privilégios, dados coluna por coluna:

| | Tabelas e colunas |
|---|---|
| Lê | endereço, nome e data das empresas; pessoa e função dos vínculos; nome e e-mail das contas; assinatura; suspensão; planos; registros `platform.*` |
| Só conta | convites em aberto, clientes ativos e propostas enviadas, sem poder ler nada do que dizem |
| Grava | o plano de uma empresa; a suspensão; a própria sessão; a auditoria |
| Não alcança | nome de cliente, valor, conteúdo de proposta, link, senha, IP e todo o resto. Uma coluna nova nasce fora, e um teste percorre todas |

Quem dá e tira o acesso é o comando `api admin`, com a dona das tabelas. Nenhuma rota faz isso.

## Decisões

- **UUID v7 gerado na API.** Os identificadores ficam em ordem de criação, o que mantém os índices compactos, e não revelam quantas linhas existem.
- **O banco também recusa o que o código não faz.** `app_user` só pode alterar o nome da empresa, a função de um vínculo, as datas em que um convite foi aceito ou cancelado e os campos editáveis de clientes, contatos, itens do catálogo e orçamentos. Mudar o número ou o autor de um orçamento, apagar a contagem da empresa, mudar um cadastro de empresa ou um contato de cliente, trocar a pessoa de um vínculo, ou o e-mail, a função ou o link de um convite já enviado, é recusado.
- **Um convite não é apagado.** Aceito ou cancelado, ele continua na tabela com a data, e um índice único parcial garante um só em aberto por e-mail em cada empresa. Quanto tempo guardar os antigos é decisão da Etapa 6.
- **`audit_logs` não tem chaves estrangeiras**, para o registro sobreviver à exclusão da pessoa ou da empresa, e um trigger recusa alterar ou apagar linhas. O Dono e o Administrador a consultam em Configurações, o último ano no máximo. Três índices respondem à tela, sempre com a empresa na frente: os mais recentes, por ação, e por pessoa e ação. O nome do cliente ou do item que aparece ali é o de hoje, lido do cadastro.
- **Uma empresa suspensa só lê.** `tenant_blocks` guarda desde quando e por quê, e não o diz por texto livre, que acabaria guardando dados de alguém. Um gatilho em 14 tabelas (`refuse_when_suspended`) recusa qualquer gravação de `app_user`, com o código `MX001`; `audit_logs` fica fora, porque baixar um PDF e sair da empresa continuam permitidos e registrados. Tirar a linha devolve tudo. O gatilho só vigia `app_user`: **a API precisa entrar no banco com essa role**.
- **Quem administra o Moxeva não aparece para a empresa.** Cada ação dela tem uma linha sem empresa, com quem fez, e as três que a empresa pode ver (plano, suspensão e reativação) ganham outra, sem nome, IP nem navegador. O banco recusa uma linha que misture as duas.
- **Uma função por pessoa em cada empresa.** `membership_roles`, prevista na Etapa 1, saiu por não ter uso; os motivos estão na seção 6.1 da [especificação da Etapa 4](../specs/etapa-4-seguranca-e-autenticacao.md).
- **Um contato aponta para o cliente pelo par empresa e cliente**, e não só pelo identificador. Assim o banco recusa um contato ligado ao cliente de outra empresa, mesmo que a API erre.
- **A busca lê uma coluna pronta** (`search_text`), sem acentos nem maiúsculas, que a API grava junto com o cadastro. A comparação procura o texto em qualquer posição, sem índice: com o limite de 10.000 clientes por empresa, cabe na meta de 50 ms. As listas em ordem alfabética usam o índice dela.
- **O tipo do cliente e o documento se conferem no banco:** pessoa só tem CPF e empresa só tem CNPJ, com ou sem letras. Os dígitos verificadores são conferidos pela API.
- **`revision` evita que uma edição apague outra.** Quem salva manda a que leu; se já mudou, a API recusa e a tela mostra o que está salvo. Arquivar não conta como edição.
- **O número do orçamento vem de uma linha por empresa** (`budget_counters`), e não do maior número existente. Excluir o último não faz o número dele voltar, e dois pedidos juntos nunca recebem o mesmo.
- **Um item de orçamento é uma cópia** do que estava no catálogo. A ligação com o item de origem serve só para impedir que ele seja excluído: mudar o catálogo não muda orçamento nenhum.
- **Os totais são gravados, e não recalculados na leitura.** A API calcula com decimais exatos, e o banco confere que o total é o subtotal menos o desconto.
- **Cliente e item em uso não podem ser excluídos.** Quem recusa é a chave estrangeira, `NO ACTION`, que ainda permite excluir a empresa inteira.
- **O histórico de um orçamento tem tabela própria** (`budget_events`), e não depende mais da auditoria, que terá prazo de guarda. As quatro ações que ele mostra são gravadas nas duas, na mesma transação. Guarda quais campos mudaram e o total antes e depois, sem o conteúdo, o IP nem o navegador. Um evento não muda, e só sai junto com o orçamento dele: o gatilho recusa apagar um direto, e aceita a exclusão em cascata.
- **Uma proposta enviada guarda o documento inteiro**, e não aponta para o orçamento ([ADR-0019](../decisions/0019-proposta-congelada-e-link-recopiavel.md)). Um gatilho recusa mudar o conteúdo, sair de uma situação final ou excluir o que foi enviado, até para a dona das tabelas. Uma coluna nova já nasce congelada, porque o gatilho lista o que pode mudar, e não o que não pode.
- **A situação mostrada é calculada em `proposal_state`.** "Visualizada" e "Vencida" não são gravadas na hora em que acontecem: saem da data da primeira visita e da validade. `expired` só é gravado quando uma versão nova é enviada. O dia é sempre o de São Paulo (`app_today`).
- **Cada orçamento tem no máximo um rascunho e uma proposta em vigor**, garantido por dois índices únicos parciais.
- **Só quem tem o link assina a resposta.** `decision_name` vazio numa proposta aprovada ou recusada quer dizer que a empresa registrou. O gatilho não deixa a empresa preencher esse campo nem inventar uma visita.
- **A logo é a única parte do documento que não congela.** Fica no banco, numa tabela só dela, e trocá-la muda também as propostas antigas. O PDF não é guardado: sai de novo a cada pedido.
- **O painel é calculado na hora**, sem tabela de resumo. Dois índices ajudam: o dos orçamentos por data e o das atividades recentes.
- **A história da proposta não tem chave para pessoas**, só aceita inserção e dura tanto quanto ela.
- **Toda empresa tem uma assinatura, e quem garante é o banco:** um gatilho a cria no Grátis junto com a empresa. A API não escolhe o plano ao criar, não exclui a assinatura nem muda o provedor.
- **A troca marcada passa a valer sozinha.** A função `current_plan` compara o dia com o de hoje em São Paulo, e nenhuma tarefa agendada precisa rodar na virada.
- **O uso é contado na hora**, sem coluna de total. As propostas do mês são as de versão 1 enviadas nele, com um índice próprio (`proposals_first_sent_idx`): só cabe um rascunho por orçamento, e uma proposta enviada não se exclui.
- **Conferir um limite trava a assinatura, e ela é sempre a última trava.** Quem já prende empresa, orçamento, proposta ou cliente só depois prende a assinatura, e ninguém faz o contrário. São três consultas separadas: travar, ler o plano e contar. Juntas, contariam com os dados de antes da espera.
