# Modelo de dados

Tabelas que existem hoje, depois do bloco 1 da Etapa 5 (clientes e catálogo). As de orçamentos e propostas entram aqui quando forem criadas. A fonte da verdade são as migrations em [`database/migrations`](../../database/migrations).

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
    tenants ||--o{ customers : "atende"
    customers ||--o{ customer_contacts : "fala por"
    tenants ||--o{ catalog_items : "vende"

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

| Contexto da transação | `tenants` | `tenant_memberships` | `tenant_invitations` | `customers`, `customer_contacts` e `catalog_items` | `audit_logs` |
|---|---|---|---|---|---|
| Empresa (`app.tenant_id`) | só a própria | só os dela | só os dela | só os dela | lê e grava só os dela |
| Pessoa (`app.user_id`) | lê as de que participa | lê os próprios vínculos | nada | nada | grava eventos sem empresa |
| Link (`app.token_hash`) | nada | nada | lê só o convite daquele link | nada | grava eventos sem empresa |
| Nenhum | nada | nada | nada | nada | grava eventos sem empresa |

Tabelas sem RLS, e por quê:

- **`users`, `user_sessions` e `auth_tokens`** são da pessoa, e não de uma empresa. O login precisa delas antes de existir contexto. Toda consulta filtra pela pessoa ou pelo hash do token.
- **`roles`, `permissions` e `role_permissions`** são catálogos iguais para todos, e `app_user` só pode lê-los.

## Decisões

- **UUID v7 gerado na API.** Os identificadores ficam em ordem de criação, o que mantém os índices compactos, e não revelam quantas linhas existem.
- **O banco também recusa o que o código não faz.** `app_user` só pode alterar o nome da empresa, a função de um vínculo, as datas em que um convite foi aceito ou cancelado e os campos editáveis de clientes, contatos e itens. Mudar um cadastro de empresa ou um contato de cliente, trocar a pessoa de um vínculo, ou o e-mail, a função ou o link de um convite já enviado, é recusado.
- **Um convite não é apagado.** Aceito ou cancelado, ele continua na tabela com a data, e um índice único parcial garante um só em aberto por e-mail em cada empresa. Quanto tempo guardar os antigos é decisão da Etapa 6.
- **`audit_logs` não tem chaves estrangeiras**, para o registro sobreviver à exclusão da pessoa ou da empresa, e um trigger recusa alterar ou apagar linhas.
- **Uma função por pessoa em cada empresa.** `membership_roles`, prevista na Etapa 1, saiu por não ter uso; os motivos estão na seção 6.1 da [especificação da Etapa 4](../specs/etapa-4-seguranca-e-autenticacao.md).
- **Um contato aponta para o cliente pelo par empresa e cliente**, e não só pelo identificador. Assim o banco recusa um contato ligado ao cliente de outra empresa, mesmo que a API erre.
- **A busca lê uma coluna pronta** (`search_text`), sem acentos nem maiúsculas, que a API grava junto com o cadastro. A comparação procura o texto em qualquer posição, sem índice: com o limite de 10.000 clientes por empresa, cabe na meta de 50 ms. As listas em ordem alfabética usam o índice dela.
- **O tipo do cliente e o documento se conferem no banco:** pessoa só tem CPF e empresa só tem CNPJ, com ou sem letras. Os dígitos verificadores são conferidos pela API.
- **`revision` evita que uma edição apague outra.** Quem salva manda a que leu; se já mudou, a API recusa e a tela mostra o que está salvo. Arquivar não conta como edição.
