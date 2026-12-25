# Modelo de dados

Tabelas que existem hoje, depois da Etapa 4. As dos módulos comerciais entram aqui quando forem criadas. A fonte da verdade são as migrations em [`database/migrations`](../../database/migrations).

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

| Contexto da transação | `tenants` | `tenant_memberships` | `tenant_invitations` | `audit_logs` |
|---|---|---|---|---|
| Empresa (`app.tenant_id`) | só a própria | só os dela | só os dela | lê e grava só os dela |
| Pessoa (`app.user_id`) | lê as de que participa | lê os próprios vínculos | nada | grava eventos sem empresa |
| Link (`app.token_hash`) | nada | nada | lê só o convite daquele link | grava eventos sem empresa |
| Nenhum | nada | nada | nada | grava eventos sem empresa |

Tabelas sem RLS, e por quê:

- **`users`, `user_sessions` e `auth_tokens`** são da pessoa, e não de uma empresa. O login precisa delas antes de existir contexto. Toda consulta filtra pela pessoa ou pelo hash do token.
- **`roles`, `permissions` e `role_permissions`** são catálogos iguais para todos, e `app_user` só pode lê-los.

## Decisões

- **UUID v7 gerado na API.** Os identificadores ficam em ordem de criação, o que mantém os índices compactos, e não revelam quantas linhas existem.
- **O banco também recusa o que o código não faz.** `app_user` só pode alterar o nome da empresa, a função de um vínculo e as datas em que um convite foi aceito ou cancelado. Trocar a pessoa de um vínculo, ou o e-mail, a função ou o link de um convite já enviado, é recusado.
- **Um convite não é apagado.** Aceito ou cancelado, ele continua na tabela com a data, e um índice único parcial garante um só em aberto por e-mail em cada empresa. Quanto tempo guardar os antigos é decisão da Etapa 6.
- **`audit_logs` não tem chaves estrangeiras**, para o registro sobreviver à exclusão da pessoa ou da empresa, e um trigger recusa alterar ou apagar linhas.
- **Uma função por pessoa em cada empresa.** `membership_roles`, prevista na Etapa 1, saiu por não ter uso; os motivos estão na seção 6.1 da [especificação da Etapa 4](../specs/etapa-4-seguranca-e-autenticacao.md).
