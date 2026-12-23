# Modelagem de ameaças (STRIDE)

Última revisão: 2026-12-22 (Etapa 4, bloco 1: contas e sessões). Revisar a cada módulo novo e sempre que um limite de confiança mudar.

Legenda de status: **Impl.** implementado e testado · **Parcial** parte implementada · **Plan.** planejado (etapa indicada).

## 1. Ativos

| Ativo | Por que importa |
|---|---|
| Dados comerciais de cada empresa (clientes, catálogo, orçamentos, propostas) | Vazamento entre empresas destrói a confiança no produto |
| Credenciais e sessões de usuários | Permitem agir em nome do usuário |
| Permissões e memberships | Definem quem pode fazer o quê em cada empresa |
| Links públicos de proposta | Expõem uma proposta a quem tiver o link |
| Trilha de auditoria | Prova do que aconteceu (não repúdio) |
| Segredos de infraestrutura (senhas do banco, chaves) | Acesso total aos dados |
| Disponibilidade do serviço | Uso comercial diário |

## 2. Entradas externas e superfícies de ataque

| Entrada | Exposição | Etapa |
|---|---|---|
| Páginas SvelteKit (SSR) | Pública | 2 |
| `/api/*` (proxy BFF → API) | Pública, autenticada a partir da Etapa 4 | 2 |
| `/healthz` (web) | Pública, sem dados | 2 |
| Formulários de cadastro, login, reset | Públicos | 4 |
| Link público de proposta (visualizar, aprovar, rejeitar) | Pública, com token | 5 |
| Área administrativa `/v1/admin/*` | Admins da plataforma | 6 |
| E-mails enviados (verificação, reset, convite) | Canal externo | 4 |
| Dependências (crates, npm, imagens, actions) | Cadeia de suprimentos | 2 |

A API e o banco **não** são superfícies diretas: ficam na rede interna.

## 3. Ameaças por área

### 3.1 Autenticação
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| S | Credential stuffing e força bruta | Argon2id; limites por e-mail + IP, por IP e por conta; senhas comuns recusadas | **Impl.** (`tests/api/login.rs`) |
| D | Bloquear a conta de outra pessoa errando a senha de propósito | O limite baixo vale para e-mail + IP; o da conta sozinha é alto; redefinir a senha zera os dois | **Impl.** (`login.rs`, `password.rs`) |
| D | Esgotar a memória com muitos logins (46 MiB por hash) | No máximo 4 hashes simultâneos, espera de 5 s e depois 503 | **Impl.** (`modules/auth/password.rs`) |
| S | Cadastrar o e-mail de outra pessoa com uma senha própria | O cadastro pede só o e-mail; nome e senha vêm depois do link | **Impl.** (`signup.rs`) |
| D | Impedir alguém de recuperar a senha esgotando os pedidos dela | Cadastro e recuperação têm limites separados; o da recuperação é baixo por e-mail + IP e alto por conta | **Impl.** (`password.rs`) |
| D | Encher a tabela de tentativas para desligar os limites | Cada limite tem espaço próprio; sem espaço, sai o contador com menos tentativas | **Impl.** (`rate_limit.rs`) |
| D | Todos os visitantes com o endereço do proxy, dividindo os mesmos limites | Com origem `https`, o web não inicia sem `ADDRESS_HEADER` | **Impl.** (`client-address.spec.ts`) |
| D | Usar o cadastro para encher a caixa de alguém | 3 e-mails por hora por endereço, excedente ignorado em silêncio | **Impl.** (`signup.rs`) |
| S | Roubo de sessão por XSS | Cookie HttpOnly; CSP com nonce sem `unsafe-inline`; Svelte escapa por padrão; `{@html}` proibido | **Impl.** (`accounts.e2e.ts`, `csp.e2e.ts`) |
| S | Fixação de sessão | Novo token após login e troca de senha; o cookie enviado antes nunca vira sessão | **Impl.** (`login.rs`, `password.rs`) |
| I | Enumeração de contas | Mesma resposta para e-mail existente ou não; e-mail enviado depois da resposta; hash fictício no login | **Impl.** (`signup.rs`, `login.rs`, `password.rs`) |
| E | Login iniciado antes de uma troca de senha abre sessão depois dela | O login confere de novo, com a linha travada, se a senha validada ainda é a atual | **Impl.** (`password.rs`) |
| T | Reuso de token de reset/verificação | Tokens de uso único, com expiração e hash no banco; um pedido novo invalida o anterior | **Impl.** (`signup.rs`, `password.rs`) |
| I | Vazar o token pela URL | A página manda o token à API no corpo; `Referrer-Policy: strict-origin`; logs sem endereço completo | **Impl.** (`tests/logs.rs`, `hooks.server.spec.ts`) |
| R | Negar uma ação na conta | `audit_logs` só aceita inserção, até para o dono das tabelas; IP como HMAC | **Impl.** (`identity_schema.rs`) |

### 3.2 Multi-tenancy
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| I | Ler dados de outra empresa (BOLA/IDOR) | Membership validada por requisição + `WHERE tenant_id` + RLS + 404 uniforme | Parcial (contexto de tenant e função `app_current_tenant()` testados) |
| T | Gravar em outra empresa trocando `tenant_id` no corpo | DTOs sem `tenant_id`; RLS `WITH CHECK` | Plan. (4) |
| I | Vazamento de contexto entre requisições na mesma conexão | `set_config(..., true)` (SET LOCAL) | **Impl.** (`tests/api/migrations.rs`) |
| E | Tabela nova esquecida sem RLS | Teste que falha se uma tabela não tiver RLS e FORCE nem estiver na lista de exceções | **Impl.** (`identity_schema.rs`) |

### 3.3 Permissões
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| E | Usuário altera a própria role | Proibido no service; auditado | Plan. (4) |
| E | Atribuir permissão que não possui | Só atribui roles cujas permissões já tem | Plan. (4) |
| E | Rota sem verificação de permissão (BFLA) | Acesso declarado em cada rota + teste que chama todas sem sessão | **Impl.** (`access.rs`); permissões por empresa no bloco 2 |
| D | Remover o último owner | Regra de negócio + teste | Plan. (4) |

### 3.4 Propostas públicas por link
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| S/I | Adivinhar link | Token de 256 bits (CSPRNG), só o hash no banco, rate limit | Plan. (5) |
| I | Usar link expirado ou revogado | Verificação no banco via função `SECURITY DEFINER` mínima; resposta idêntica para inválido/expirado/revogado | Plan. (5) |
| R | Cliente nega ter aprovado | Evento imutável com data, nome informado, hash do IP, UA e snapshot da versão aprovada | Plan. (5) |
| I | Indexação por buscadores | `noindex`, `Referrer-Policy` | Plan. (5) |

### 3.5 Área administrativa
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| E | Usuário comum acessa rotas admin | `platform_admins` concedido só via CLI; sub-router separado; pool `app_admin` | Plan. (6) |
| S | Sessão admin roubada | Sessões curtas (30 min inatividade), MFA prioritário | Plan. (6+) |
| R | Ação admin sem rastro | Auditoria obrigatória de toda ação | Plan. (6) |

### 3.6 Exportação de documentos (PDF)
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| I | Exportar documento de outra empresa | Mesma autorização da leitura, antes de gerar | Plan. (5) |
| D | Gerar PDFs enormes em massa | Semáforo, timeout, limite de itens, rate limit | Plan. (5) |
| I/E | Template acessa arquivos ou rede | Typst com resolvedor de arquivos próprio, sem rede | Plan. (5) |

### 3.7 Gestão de usuários
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| T | Convite reutilizado ou usado por outra pessoa | Token de uso único, expiração, vinculado ao e-mail convidado | Plan. (4) |
| I | Membro removido continua com acesso | Remoção revoga sessões e é verificada a cada requisição | Plan. (4) |

### 3.8 BFF e infraestrutura (já presentes)
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| T | CSRF a partir de outro site | Origin obrigatório e igual à do app em POST/PUT/PATCH/DELETE; `SameSite=Lax`; a API confere o Origin de novo | **Impl.** (`proxy.spec.ts`, `client.spec.ts`, `tests/api/http.rs`) |
| E | SSRF pelo proxy (`/api/http://...`) | Host de destino fixo pela configuração | **Impl.** (`proxy.spec.ts`) |
| S | Forjar IP ou request id para enganar logs e rate limit | BFF sobrescreve `X-Forwarded-For` e `X-Request-Id` | **Impl.** |
| I | Vazar detalhes internos em erros | problem+json genérico; erros de banco e de rede só nos logs | **Impl.** |
| I | Clickjacking | `frame-ancestors 'none'` e `X-Frame-Options: DENY` | **Impl.** |
| D | Corpos grandes e requisições lentas | Limite de corpo, timeout, limite de concorrência | **Impl.** (API) |
| E | Container comprometido escala privilégios | Não-root, `cap_drop: ALL`, `no-new-privileges`, `read_only` | Impl. no Compose, **não verificado** (Docker ainda não instalado) |
| T | Dependência ou action maliciosa | Lockfiles, actions por SHA, cargo-deny, auditorias, Dependabot | Impl., **não executado** (repositório ainda sem CI rodando) |

## 4. Riscos aceitos

| Risco | Justificativa | Revisão |
|---|---|---|
| `openapi-typescript` declara `typescript ^5` e o projeto usa TS 6 | Ferramenta só de desenvolvimento; tipos verificados pelo `svelte-check` (ADR-0003) | Ao atualizar o gerador ou o TypeScript |
| Senhas das roles do banco em variáveis de ambiente no ambiente local | Apenas desenvolvimento; produção usará Docker secrets | Etapa 7 |
