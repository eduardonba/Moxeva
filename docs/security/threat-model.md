# Modelagem de ameaças (STRIDE)

Última revisão: 2026-12-21 (Etapa 2). Revisar a cada módulo novo e sempre que um limite de confiança mudar.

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
| S | Credential stuffing e força bruta | Argon2id, rate limit por IP e por conta, backoff, bloqueio temporário | Plan. (4) |
| S | Roubo de sessão por XSS | Cookie HttpOnly; CSP com nonce sem `unsafe-inline`; Svelte escapa por padrão; `{@html}` proibido | Parcial (CSP impl.) |
| S | Fixação de sessão | Novo token após login e mudança de privilégio | Plan. (4) |
| I | Enumeração de contas | Mensagens e tempos de resposta iguais para e-mail existente ou não | Plan. (4) |
| T | Reuso de token de reset/verificação | Tokens de uso único, com expiração e hash no banco | Plan. (4) |

### 3.2 Multi-tenancy
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| I | Ler dados de outra empresa (BOLA/IDOR) | Membership validada por requisição + `WHERE tenant_id` + RLS + 404 uniforme | Parcial (contexto de tenant e função `app_current_tenant()` testados) |
| T | Gravar em outra empresa trocando `tenant_id` no corpo | DTOs sem `tenant_id`; RLS `WITH CHECK` | Plan. (4) |
| I | Vazamento de contexto entre requisições na mesma conexão | `set_config(..., true)` (SET LOCAL) | **Impl.** (`tests/migrations.rs`) |
| E | Tabela nova esquecida sem RLS | Teste que falha se tabela com `tenant_id` não tiver RLS e FORCE | Plan. (4) |

### 3.3 Permissões
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| E | Usuário altera a própria role | Proibido no service; auditado | Plan. (4) |
| E | Atribuir permissão que não possui | Só atribui roles cujas permissões já tem | Plan. (4) |
| E | Rota sem verificação de permissão (BFLA) | Guarda declarado por rota + teste de inventário | Plan. (4) |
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
| T | CSRF a partir de outro site | Origin obrigatório e igual à do app em POST/PUT/PATCH/DELETE; `SameSite=Lax` (Etapa 4) | **Impl.** (BFF) |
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
