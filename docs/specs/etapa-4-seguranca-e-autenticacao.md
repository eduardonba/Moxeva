# Etapa 4 — Contas, empresas, permissões e isolamento

- **Status:** aprovada (2026-12-22)
- **Base:** relatório da Etapa 1, seções 5 a 8 e 11 ([etapa-1-relatorio-de-planejamento.md](../planning/etapa-1-relatorio-de-planejamento.md)); ADR-0001 (BFF), ADR-0008 (RLS) e ADR-0009 (sessões)
- **Muda decisões anteriores:** [ADR-0017](../decisions/0017-contas-so-com-email-confirmado.md) e [ADR-0018](../decisions/0018-contextos-de-rls.md)

## 1. Intenção

Dar ao Moxeva pessoas, empresas e permissões, com a garantia testada de que **uma empresa nunca vê nem altera dados de outra**. Todas as telas das etapas 5 e 6 dependem desta base: quem está usando, em nome de qual empresa e com quais permissões.

O repositório é portfólio. Autenticação e isolamento são as partes que um avaliador técnico lê primeiro, então o código precisa ser fácil de seguir, e cada garantia precisa ter um teste que a prove.

## 2. Objetivos, não objetivos e antiobjetivos

**Objetivos**
- Criar conta com e-mail confirmado **antes** do primeiro acesso (decisão de 2026-12-22).
- Entrar, sair, recuperar e trocar a senha, e encerrar o acesso em outros dispositivos.
- Criar empresas, alternar entre elas e renomeá-las.
- Convidar pessoas por e-mail, mudar a função delas e removê-las.
- Três barreiras independentes de isolamento: a API confere o vínculo, a consulta filtra, o PostgreSQL bloqueia.
- Gravar auditoria de tudo o que envolve acesso e permissão.

**Não objetivos**
- Login em duas etapas (MFA), login com Google e passkeys: evolução futura, com prioridade para administradores da plataforma.
- Área administrativa, tela de consulta da auditoria, retenção e exclusão de conta ou de empresa (LGPD): Etapa 6.
- Troca de e-mail da conta: Etapa 6, junto com a exclusão.
- Dados cadastrais da empresa (CNPJ, razão social, moeda, numeração): Etapa 5, quando a proposta precisar deles.
- Funções personalizadas por empresa.
- Provedor de e-mail de produção (D14, Etapa 7). O envio por SMTP fica pronto e testado localmente.

**Antiobjetivos (fracasso mesmo que funcione)**
- Regra de permissão que só existe no frontend.
- Rota nova que esquece a verificação e ninguém percebe.
- Mensagem ou comportamento que revele se um e-mail tem conta.
- Senha, token ou cookie em log, URL da API ou resposta JSON.

## 3. Abordagens consideradas

| Decisão | Opções | Escolha e motivo |
|---|---|---|
| Quem autentica | Serviço externo (Auth0, Clerk) · biblioteca de sessão pronta (`tower-sessions`) · módulo próprio sobre bibliotecas de criptografia | **Módulo próprio** (ADR-0009). O serviço externo tira os dados de casa e custa por usuário. A biblioteca guarda a sessão como um pacote opaco, o que atrapalha listar e encerrar dispositivos. Só a lógica é nossa: hash, sorteio e SMTP vêm de `argon2`, `getrandom`, `sha2` e `lettre`. |
| Confirmação de e-mail | Antes de entrar · depois de entrar | **Antes** (decidido). Evita descobrir quem tem conta e cadastro com e-mail alheio. |
| Quando definir a senha | No cadastro · no link de confirmação | **No link** (seção 4.1). Fecha o sequestro prévio de conta e elimina o estado "conta não confirmada". |
| Leitura sem empresa ativa | Função `SECURITY DEFINER` · contextos de RLS adicionais | **Contextos** (seção 6.2). Com `FORCE ROW LEVEL SECURITY`, a função rodaria como dona da tabela e também seria barrada. |
| Limite de tentativas | Redis · tabela no banco · memória do processo | **Memória** (R7 da Etapa 1). Há uma só instância na v1. Fica atrás de uma interface para trocar depois. |

## 4. Fluxos

### 4.1 Criar conta

1. `/cadastro` pede **só o e-mail**.
2. A resposta é sempre "Confira seu e-mail", exista a conta ou não. O trabalho acontece em segundo plano, para o tempo de resposta também ser igual.
   - E-mail sem conta: recebe um link que vale 24 horas e só funciona uma vez.
   - E-mail com conta: recebe "Você já tem uma conta", com links para entrar e recuperar a senha.
3. O link abre `/cadastro/confirmar?token=…`, que mostra o e-mail confirmado e pede **nome e senha**. Abrir a página não gasta o token: leitores de e-mail costumam abrir links sozinhos. Só o envio do formulário gasta.
4. A conta é criada, a sessão começa e a pessoa segue para criar a empresa. Se nesse meio-tempo o e-mail já ganhou conta (por um convite, por exemplo), o link vale como já usado.

**Por que a senha vem depois.** Se ela viesse no cadastro, alguém poderia cadastrar o e-mail de outra pessoa com uma senha própria e esperar o dono do e-mail clicar no link, ficando com acesso à conta. Com a senha definida por quem abriu o link, isso é impossível. Por consequência, **toda linha de `users` tem e-mail confirmado**.

### 4.2 Entrar e sair

- `/entrar` pede e-mail e senha. Qualquer falha mostra "E-mail ou senha incorretos".
- Depois de entrar, a pessoa vai para: a página pedida (`voltar=`, só caminho interno), ou a última empresa usada (se ainda participar dela), ou a única empresa, ou a lista de empresas, ou a criação da primeira empresa.
- Sair apaga a sessão no banco e o cookie.

### 4.3 Recuperar e trocar a senha

- `/recuperar-senha` pede o e-mail e sempre responde a mesma coisa. O link vale 30 minutos e só funciona uma vez.
- Definir a nova senha encerra **todas** as sessões e leva para `/entrar`.
- Trocar a senha em `/conta/seguranca` exige a senha atual, encerra as **outras** sessões e troca o token da atual.
- Nos dois casos, a pessoa recebe o aviso "Sua senha foi alterada".

### 4.4 Dispositivos conectados

`/conta/seguranca` lista as sessões (navegador, sistema, IP, último uso, "este dispositivo"). Dá para encerrar uma, ou todas as outras de uma vez. A atual termina pelo botão Sair.

### 4.5 Empresas

- `/empresas/nova` pede só o nome. Quem cria vira **Dono**.
- O endereço (`/t/atelie-lume`) nasce do nome, sem acentos. Se já existir ou for reservado, ganha um sufixo aleatório de 4 caracteres. Não muda quando a empresa é renomeada, para não quebrar links.
- Cada pessoa pode ser Dono de até 5 empresas, para conter abuso. ~~A Etapa 6 troca esse número pelo limite do plano.~~ **Corrigido em 2026-12-31:** o número não depende do plano, que é de cada empresa, e não da pessoa ([especificação da Etapa 6](etapa-6-administracao-e-assinaturas.md), seção 4).
- O seletor no cabeçalho lista as empresas da pessoa e leva para "Criar empresa".

### 4.6 Convites

1. Dono ou Administrador informa e-mail e função. O link vale 7 dias.
2. O link vai **só por e-mail**. Nem a API nem a tela o mostram a quem convidou: com ele em mãos, essa pessoa poderia criar uma conta confirmada com o e-mail de outra.
3. Convidar de novo o mesmo e-mail substitui o convite pendente. Convidar quem já participa mostra erro.
4. `/convite?token=…` mostra empresa, quem convidou e a função, e então:

| Situação de quem abre | O que aparece |
|---|---|
| E-mail convidado sem conta | Nome e senha na própria página; a conta nasce e já entra na empresa |
| E-mail convidado com conta, sem sessão | "Entrar para aceitar", com volta para o convite |
| Com sessão do e-mail convidado | Botão "Aceitar convite" |
| Com sessão de outro e-mail | Aviso para sair e entrar com o e-mail convidado |
| Convite inválido, usado, vencido ou cancelado | Uma única mensagem para todos os casos |

5. Quem está logado ao aceitar recebe um token de sessão novo.
6. Remover ou rebaixar alguém cancela os convites pendentes que essa pessoa criou. Sem isso, um Administrador prestes a ser removido deixaria uma porta aberta.

### 4.7 Membros

- Mudar função e remover valem na **próxima requisição** da pessoa, porque a API consulta a permissão a cada requisição.
- Qualquer pessoa pode sair da empresa, exceto o último Dono.

## 5. Funções e permissões

Uma função por pessoa em cada empresa. As funções são fixas nesta versão.

| Permissão | Dono | Administrador | Vendas | Leitura | Para quê |
|---|:-:|:-:|:-:|:-:|---|
| `tenant.update` | ✓ | ✓ | | | Renomear a empresa |
| `members.read` | ✓ | ✓ | | | Ver membros e convites |
| `members.manage` | ✓ | ✓ | | | Convidar, mudar função, remover |
| `owners.manage` | ✓ | | | | Promover, rebaixar ou remover um Dono |

Chaves internas: `owner`, `admin`, `sales`, `viewer`. As permissões comerciais (`customers.write`, `proposals.send`…) entram na Etapa 5, junto com os módulos. Até lá, Vendas e Leitura só veem a página inicial da empresa.

**Regras contra escalonamento**
1. Ninguém altera a própria função.
2. Só dá para conceder uma função cujas permissões você já tem todas.
3. Só dá para alterar ou remover alguém cuja função **atual** também cabe nas suas permissões. Um Administrador não mexe num Dono.
4. A empresa nunca fica sem Dono. Toda mudança de membros trava a linha da empresa (`SELECT … FOR NO KEY UPDATE`, que não faz esperar quem só abre a empresa), então dois Donos saindo ao mesmo tempo não deixam a empresa órfã.
5. Toda mudança é auditada na mesma transação: se a auditoria falhar, a mudança não acontece.

## 6. Dados

### 6.1 Tabelas

Convenções da Etapa 1, seção 6.1 (UUID v7, `timestamptz`, `CHECK` de tamanho, gatilho de `updated_at`).

**Identidade, sem RLS (não pertencem a uma empresa)**

- `users`: `id`, `email` (citext, único, até 254), `name` (1 a 80), `password_hash`, `password_changed_at`, `last_tenant_id` (FK, `ON DELETE SET NULL`), `created_at`, `updated_at`
- `user_sessions`: `id`, `user_id` (FK, cascade), `token_hash` (32 bytes, único), `created_at`, `last_seen_at`, `idle_expires_at`, `absolute_expires_at`, `ip` (inet), `user_agent` (até 300)
- `auth_tokens`: `id`, `purpose` (`signup` ou `password_reset`), `email` (só em `signup`), `user_id` (só em `password_reset`), `token_hash` (único), `expires_at`, `used_at`, `created_at`. Um `CHECK` garante exatamente um entre `email` e `user_id`, conforme a finalidade.

**Catálogos fixos, somente leitura para a aplicação**

- `roles`: `key` (PK), `name`
- `permissions`: `key` (PK), `description`
- `role_permissions`: `role_key`, `permission_key` (PK composta)

**Empresa, com RLS `ENABLE` + `FORCE`**

- `tenants`: `id`, `slug` (único, 3 a 50, `^[a-z0-9]+(-[a-z0-9]+)*$`), `name` (1 a 80), `created_at`, `updated_at`
- `tenant_memberships`: `id`, `tenant_id`, `user_id`, `role_key` (FK), `created_at`, `updated_at`; único `(tenant_id, user_id)`; índice `(user_id)`
- `tenant_invitations`: `id`, `tenant_id`, `email`, `role_key`, `token_hash` (único), `invited_by` (FK), `expires_at`, `accepted_at`, `revoked_at`, `created_at`; único parcial `(tenant_id, email)` enquanto não aceito nem cancelado (um convite vencido ainda ocupa a vaga, e convidar de novo o cancela)
- `audit_logs`: `id`, `tenant_id` (nulo em eventos de conta), `actor_user_id`, `action`, `entity_type`, `entity_id`, `changes` (jsonb), `ip_hash`, `user_agent`, `request_id`, `created_at`; índices `(tenant_id, created_at DESC)` e `(actor_user_id, created_at DESC)`. Sem chaves estrangeiras, para o registro sobreviver à exclusão da pessoa ou da empresa

**Diferenças em relação à Etapa 1, e por quê**

| Antes | Agora | Motivo |
|---|---|---|
| `users.email_verified_at` | Não existe | Toda conta nasce confirmada (4.1) |
| `users.failed_login_count`, `locked_until` | Não existem | O limite é por conta e IP juntos, em memória (7.3) |
| `user_sessions.revoked_at` | A linha é apagada | Menos um estado para verificar; o histórico fica na auditoria |
| `tenant_memberships.status` | Não existe | Suspender não foi pedido; remover apaga o vínculo e a auditoria guarda o registro |
| `membership_roles` | `tenant_memberships.role_key` | Uma função por pessoa dispensa a tabela de ligação |
| `roles.tenant_id` | Não existe | Funções personalizadas ficam para o futuro |
| PK UUID em `roles` e `permissions` | Chave em texto | São catálogos fixos; `role_key = 'owner'` se lê sozinho em consultas e na auditoria |
| Último tenant na sessão | `users.last_tenant_id` | A sessão é nova a cada login, então perderia justamente o que precisava lembrar |

### 6.2 Contextos de RLS

Todo contexto é definido com `set_config(…, true)`, vale só na transação e **nunca convive com outro**: abrir um limpa os demais.

| Contexto | Variável | Libera | Uso |
|---|---|---|---|
| Empresa | `app.tenant_id` | Leitura e escrita das linhas daquela empresa | Toda operação dentro de uma empresa |
| Pessoa | `app.user_id` | **Só leitura** dos próprios vínculos e das empresas deles | Listar "minhas empresas", resolver o endereço da URL |
| Token | `app.token_hash` | **Só leitura** da linha de convite com aquele hash | Abrir um convite; na Etapa 5, abrir uma proposta |

- Sem contexto nenhum, nenhuma linha aparece.
- Se os contextos convivessem, a lista de membros da empresa A traria também os vínculos da própria pessoa em outras empresas. Por isso a exclusividade tem teste.
- A API **gera** o id de uma empresa nova e abre o contexto com ele antes do `INSERT`.
- `audit_logs`: inserir exige `tenant_id` nulo ou da empresa ativa. Ler exige empresa ativa, então eventos de conta não são legíveis pela aplicação.
- `app_user` não recebe `UPDATE` nem `DELETE` em `audit_logs`, e um gatilho recusa `UPDATE`, `DELETE` e `TRUNCATE` até para o dono da tabela.

### 6.3 No código Rust

- `UserTx`, `TokenTx` e `TenantTx` são os únicos tipos que abrem cada contexto. Repositórios de empresa só aceitam `TenantTx`.
- `TenantTx` só nasce de um `TenantContext`, que só nasce da verificação do vínculo (ou de um convite válido). Esquecer a verificação vira **erro de compilação**.
- A permissão faz parte do tipo do extrator: `Authorized<MembersManage>` entrega o `TenantContext` só se a pessoa tiver a permissão.
- No contexto de token só o convite é legível. Para mostrar o nome da empresa, a API valida o convite e então abre o `TenantTx` da empresa dele.
- O enum de permissões do Rust e a tabela `role_permissions` são comparados por um teste.

## 7. Segurança

### 7.1 Senhas

- Argon2id, 46 MiB, 2 iterações, 1 via, no formato PHC. O custo inicial, 19 MiB, levava cerca de 50 ms na máquina de desenvolvimento, abaixo da meta da seção 7.8. Se os parâmetros mudarem, o hash é refeito no próximo login.
- De 12 a 128 caracteres, sem regra de composição e sem cortar espaços. Colar é permitido, e há botão para mostrar a senha.
- Recusa senhas de uma lista com pelo menos 3.000 senhas comuns de 12 ou mais caracteres, embutida na API, e senhas que contenham "moxeva" ou a parte do e-mail antes do `@` (quando tem 4 ou mais caracteres).
- No máximo 4 hashes ao mesmo tempo, fora das threads que atendem requisições. Espera de até 5 s e depois 503. Cada hash usa 46 MiB, então sem esse teto o login seria um caminho fácil para derrubar o servidor.
- E-mail inexistente também passa por um hash fictício.

### 7.2 Sessões

- Token de 256 bits; o banco guarda só o SHA-256.
- Cookie `__Host-sid`: `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`, 30 dias.
- Vence com 7 dias sem uso ou 30 dias no total. O último uso é gravado no máximo a cada 5 minutos, para não escrever no banco a cada requisição.
- Token novo ao entrar, trocar a senha, criar empresa e aceitar convite.
- Uma limpeza de hora em hora apaga sessões e tokens vencidos.

### 7.3 Limites de tentativas

Resposta 429 com `Retry-After`. IPv6 conta por bloco /64.

| Ação | Limite |
|---|---|
| Login, por e-mail + IP | 10 falhas em 15 min |
| Login, por IP | 60 falhas em 15 min |
| Login, por e-mail | 100 falhas em 1 h |
| Cadastro, por e-mail | 3 em 1 h (excedente é ignorado em silêncio, com a mesma resposta) |
| Recuperação, por e-mail + IP | 3 em 1 h |
| Recuperação, por e-mail | 20 em 1 h (excedente é ignorado em silêncio) |
| Cadastro e recuperação, por IP | 20 em 1 h |
| Uso de tokens (abrir ou enviar), por IP | 30 em 15 min |
| Convites, por empresa | 20 em 1 h e 50 pendentes |
| Convites, por e-mail convidado em cada empresa | 3 em 1 h |
| Convites, por quem convida, somando as empresas | 40 em 1 h |
| Convites, por e-mail convidado, somando as empresas | 20 em 1 h |
| Demais rotas, por pessoa | 300 em 1 min |
| Rotas públicas, por IP | 120 em 1 min |

- O limite por conta sozinho é alto de propósito, no login e na recuperação: um limite baixo deixaria qualquer um bloquear um cliente, ou impedir que ele recupere a senha. Redefinir a senha zera os contadores da conta.
- Os dois limites de convite que somam as empresas existem porque cada empresa nova começaria a contar do zero. O do e-mail convidado é maior que os 15 que uma conta com 5 empresas consegue mandar: sozinha, ela não impede que outros convidem a mesma pessoa.
- Cada limite guarda até 10.000 contadores, com limpeza periódica, para não virarem eles mesmos um caminho de esgotamento de memória. Sem espaço, sai o contador com menos tentativas: encher a tabela não desliga o limite nem apaga quem já errou muito.
- Sair da conta nunca é recusado por limite: só quem não tinha sessão gasta o das rotas públicas.

### 7.4 Requisições

- A API exige `Origin` igual a `PUBLIC_APP_ORIGIN` em todo método que altera dados. O BFF já verifica; a API passa a verificar também.
- O IP do cliente vem do `X-Forwarded-For` definido pelo BFF, e só é aceito se a conexão vier de rede local ou privada. Atrás de um proxy, o BFF lê o endereço do header indicado em `ADDRESS_HEADER`; com origem `https` e sem essa variável, o web não inicia, porque todos os visitantes dividiriam o endereço do proxy e os mesmos limites.
- Quem não participa da empresa recebe **404**. Quem participa sem a permissão recebe **403**.
- Erros de validação: 422 com `errors: [{ field, code, message }]`.
- Páginas com token usam `Referrer-Policy: strict-origin`: outros endereços recebem só o domínio, nunca o token. `no-referrer` faria o navegador enviar `Origin: null` nos formulários, e a proteção contra CSRF os recusaria. O token chega à API no corpo, nunca na URL.
- Páginas com sessão são `Cache-Control: private, no-store`.

### 7.5 E-mails

- `MAIL_TRANSPORT=file` grava cada mensagem como `.html` em `.mail/`, fora do Git. `MAIL_TRANSPORT=smtp` usa o `lettre` com TLS. Em produção, a API recusa iniciar com `file`.
- O envio sai de uma fila em memória com 3 tentativas. Se o processo cair, a pessoa pede de novo.
- Nomes de pessoa e de empresa são escapados no HTML. O e-mail de cadastro não leva nenhum texto digitado por quem pediu, para não servir de veículo de spam. O convite leva o nome da empresa e de quem convidou; por isso esses nomes recusam endereços de site (`://`, `www.`) e caracteres de controle.
- Mensagens: confirmar cadastro, você já tem uma conta, redefinir senha, senha alterada e convite.

### 7.6 Auditoria

Ações gravadas: `auth.signup`, `auth.login`, `auth.login_failed`, `auth.logout`, `auth.password_reset`, `auth.password_changed`, `auth.session_revoked`, `tenant.created`, `tenant.updated`, `invitation.created`, `invitation.resent`, `invitation.revoked`, `invitation.accepted`, `member.role_changed`, `member.removed`, `member.left`, `access.denied`.

O IP entra como HMAC-SHA256 com chave própria (`AUDIT_IP_KEY`), porque um hash simples de IPv4 se reverte testando todos os endereços. Falha de login com e-mail inexistente grava o evento **sem** o e-mail digitado: às vezes a pessoa digita a senha no campo errado.

### 7.7 Dados pessoais guardados

| Dado | Para quê | Até quando |
|---|---|---|
| Nome, e-mail, hash da senha | Conta | Enquanto a conta existir (exclusão na Etapa 6) |
| IP e navegador da sessão | Mostrar os dispositivos à própria pessoa | Fim da sessão |
| E-mail convidado | Enviar e exibir o convite | Retenção definida na Etapa 6 |
| HMAC do IP e navegador na auditoria | Investigar incidentes | Retenção definida na Etapa 6 |

### 7.8 Requisitos não funcionais

- Fluxos de conta utilizáveis só com teclado e sem JavaScript, WCAG 2.2 AA nos dois temas.
- Login entre 100 e 500 ms na máquina de desenvolvimento, quase todo gasto no Argon2id. O valor é medido e registrado no fim do bloco 1.
- Conferir sessão, vínculo e permissões custa no máximo 2 consultas por requisição, fora a abertura da transação.
- As páginas públicas ficam abaixo de 100 KB de JavaScript inicial (gzip). As medidas da Etapa 3 (63,6 KB na página inicial) não contavam o motor do SvelteKit; as corretas estão em `docs/security/security-test-results.md`.

### 7.9 Configuração nova

`MAIL_TRANSPORT`, `SMTP_USERNAME`, `SMTP_PASSWORD` e `AUDIT_IP_KEY` entram no `.env.example` sem valores reais. A API recusa iniciar em produção sem `AUDIT_IP_KEY`, com `MAIL_TRANSPORT=file` ou com `PUBLIC_APP_ORIGIN` que não seja `https`. A pasta `.mail/` entra no `.gitignore`.

## 8. API

Prefixo `/v1`. Toda rota declara o acesso: pública, com sessão ou com permissão.

| Rota | Acesso | Resposta |
|---|---|---|
| `POST /auth/signup` `{email}` | Pública | 202, sempre igual |
| `POST /auth/signup/inspect` `{token}` | Pública | 200 `{email}` ou 404 |
| `POST /auth/signup/complete` `{token, name, password}` | Pública | 201 + cookie |
| `POST /auth/login` `{email, password}` | Pública | 200 + cookie, ou 401 |
| `POST /auth/logout` | Pública | 204, mesmo sem sessão |
| `POST /auth/password-reset` `{email}` | Pública | 202, sempre igual |
| `POST /auth/password-reset/inspect` `{token}` | Pública | 204 ou 404 |
| `POST /auth/password-reset/complete` `{token, password}` | Pública | 204 |
| `GET /me` | Sessão | Pessoa, empresas (endereço, nome, função), última empresa |
| `PATCH /me` `{name}` | Sessão | 200 |
| `PUT /me/password` `{current_password, new_password}` | Sessão | 204 + cookie novo |
| `GET /me/sessions` · `DELETE /me/sessions/{id}` · `DELETE /me/sessions` (as outras) | Sessão | 200 · 204 · 204 |
| `POST /tenants` `{name}` | Sessão | 201 + cookie novo |
| `GET /t/{slug}` | Membro | Nome, função e permissões; grava a última empresa usada |
| `PATCH /t/{slug}` `{name}` | `tenant.update` | 200 |
| `POST /t/{slug}/leave` | Membro | 204, ou 409 se for o último Dono |
| `GET /t/{slug}/members` | `members.read` | Página de membros |
| `PATCH /t/{slug}/members/{id}` `{role}` · `DELETE …/{id}` | `members.manage` | 200 · 204, ou 409 se for o último Dono |
| `GET /t/{slug}/invitations` · `POST` `{email, role}` | `members.read` · `members.manage` | Página de pendentes · 201 |
| `POST /t/{slug}/invitations/{id}/resend` · `DELETE …/{id}` | `members.manage` | 204 · 204 |
| `POST /invitations/inspect` `{token}` | Pública | Empresa, quem convidou, função, e-mail, se já há conta; ou 404 |
| `POST /invitations/accept` `{token}` | Sessão | 200 `{slug}` + cookie novo, ou 409 se for outro e-mail |
| `POST /invitations/signup` `{token, name, password}` | Pública | 201 `{slug}` + cookie, ou 409 se o e-mail já tiver conta |

O corpo de entrada recusa campos desconhecidos e nunca contém `tenant_id`, `user_id` nem permissões.

## 9. Telas

Textos em português simples, componentes da Etapa 3, funcionando também **sem JavaScript** (form actions). Superforms 3 com Zod 4 validam no navegador para dar resposta rápida; a API valida de novo e é ela que decide.

| Área | Rotas |
|---|---|
| Pública (cartão central com a marca) | `/entrar`, `/cadastro`, `/cadastro/confirmar`, `/recuperar-senha`, `/recuperar-senha/nova`, `/convite` |
| Com sessão, fora de empresa | `/empresas`, `/empresas/nova`, `/conta`, `/conta/seguranca` |
| Dentro da empresa (AppShell) | `/t/[slug]` (Início), `/t/[slug]/membros`, `/t/[slug]/configuracoes` |

- **Menu lateral:** Início, Membros e Configurações, conforme a permissão. Os módulos comerciais só aparecem quando existirem.
- **Início:** saudação, empresa e função, e atalho para convidar pessoas, se permitido. Sem números nem gráficos até haver dados reais.
- **Página inicial `/`:** ganha "Entrar" e "Criar conta", ou "Ir para minha empresa" com sessão.
- **Remover membro, sair da empresa e cancelar convite** pedem confirmação num diálogo que diz o que vai acontecer.
- **Formulários:** foco no primeiro campo com erro, botão com estado de carregamento, `autocomplete` correto (`username`, `current-password`, `new-password`) para gerenciadores de senha.
- **API fora do ar:** página de erro própria. Nunca redireciona para o login, para não parecer que a pessoa foi desconectada.

**No servidor do SvelteKit**
- O cliente da API passa a receber a requisição e repassar cookie, IP, `Origin` e id. O cookie de sessão que a API devolve é copiado para a resposta por uma única função.
- `hooks.server.ts` carrega a sessão só nas áreas protegidas e só quando há cookie.
- O Zod 4 tenta compilar código em tempo de execução, o que a CSP bloqueia e registra como violação. Ele será configurado com `jitless`.

## 10. Entrega em três blocos

Cada bloco tem API, telas, testes e documentação de segurança, e termina com tudo verde. O plano de implementação de cada um só é escrito quando o anterior termina.

### Bloco 1 — Contas e sessões
Tabelas de identidade e auditoria, senhas, sessões, limites, e-mails, telas públicas e `/conta`. Como as empresas ainda não existem, quem entra vai para `/conta`, e `last_tenant_id` só é criada no bloco 2. `audit_logs` já nasce com RLS.

**Pronto quando**
- [x] Dá para criar conta, sair, entrar, recuperar a senha e encerrar outro dispositivo, do começo ao fim, num navegador de teste (`tests/accounts/accounts.e2e.ts`)
- [x] Cadastro, login e recuperação respondem igual para e-mail com e sem conta (`signup.rs`, `login.rs`, `password.rs`)
- [x] Token usado, vencido ou inventado recebe a mesma resposta (`signup.rs`, `password.rs`)
- [x] Sessão vencida, encerrada ou com token antigo recebe 401 (`sessions.rs`, `login.rs`, `password.rs`)
- [x] O 11º erro de senha recebe 429, e outra pessoa, de outro IP, ainda consegue entrar naquela conta (`login.rs`)
- [x] Nenhuma senha ou token aparece nos logs capturados durante os testes (`tests/logs.rs`)
- [x] Nem o dono da tabela consegue alterar ou apagar um registro de auditoria (`identity_schema.rs`)

### Bloco 2 — Empresas e isolamento
Tabelas de empresa, RLS, funções e permissões, criação e troca de empresa, área logada real.

**Pronto quando**
- [x] Um teste percorre o banco e falha se uma tabela com `tenant_id` não tiver RLS `ENABLE` e `FORCE`, ou se uma tabela acessível à aplicação sem RLS não estiver numa lista explícita (`identity_schema.rs`, `tenant_isolation.rs`)
- [x] Testes **direto no banco**, como `app_user`, provam que o contexto da empresa A não lê, altera nem insere dados da B, e que sem contexto nada aparece (`tenant_isolation.rs`)
- [x] Um teste percorre todas as rotas da API e falha se alguma não declarar o acesso; as declaradas são chamadas sem sessão (401), por quem não é da empresa (404) e sem permissão (403) (`access.rs`)
- [x] Duas abas em empresas diferentes gravam cada uma na sua (`tenants.rs`, `tests/accounts/tenants.e2e.ts`)

### Bloco 3 — Membros e convites
Convites, mudança de função, remoção, saída, e uma conta de demonstração.

**Pronto quando**
- [x] As cinco regras da seção 5 têm teste, inclusive dois Donos saindo ao mesmo tempo (`member_changes.rs`, `invitations.rs`)
- [x] Convite usado, vencido, cancelado ou aberto com outro e-mail não dá acesso (`invitation_accept.rs`, `tests/accounts/members.e2e.ts`)
- [x] Nenhuma resposta da API contém o link ou o token de um convite (`invitations.rs`)
- [x] Quem é removido perde o acesso na requisição seguinte (`member_changes.rs`, `tests/accounts/members.e2e.ts`)
- [x] `api seed-demo` cria uma conta e uma "Empresa de demonstração", só em desenvolvimento, com senha sorteada e mostrada uma vez no terminal (`seed_demo.rs`)

## 11. Testes

- **Banco e API:** um só banco, `app_test`, criado uma vez e mantido entre execuções. Criar um por teste (`#[sqlx::test]`) leva de 16 segundos a 16 minutos num HD mecânico. Cada teste usa e-mails próprios e nunca conta linhas que não são suas. Toda conexão da API assume a role `app_user`; com a dona das tabelas, o RLS não estaria sendo testado de verdade.
- **Um executável:** os testes de integração ficam em `tests/api`, um módulo por assunto. Só o de logs fica separado, porque captura os logs do processo inteiro.
- **Relógio:** vencimentos são testados mudando as datas no banco, sem esperar.
- **Componentes:** formulários com teclado, erros e estados de carregamento.
- **Ponta a ponta:** Playwright contra o build do SvelteKit, a API compilada e um banco próprio (`app_e2e`), lendo os links em `.mail/`. O axe roda em todas as telas novas, nos dois temas e a 375 px.
- **Consultas SQL:** passam a usar as macros verificadas do SQLx, com os metadados versionados em `.sqlx`, para o CI compilar sem banco.

## 12. Dependências novas

| Pacote | Versão | Uso |
|---|---|---|
| `argon2` | 0.6 | Hash de senha |
| `getrandom`, `sha2`, `hmac` | 0.4 · 0.11 · 0.13 | Sorteio de tokens, hash de tokens, HMAC do IP |
| `lettre` | 0.11 | SMTP, com TLS por `rustls` |
| `validator` | 0.21 | Validação dos dados de entrada (obrigatório na stack) |
| `sveltekit-superforms` | 3.1 | Formulários (obrigatório na stack; aceita SvelteKit 3) |
| `zod` | 4.6 | Validação no frontend (obrigatório na stack) |

O limite de tentativas é código próprio: precisamos contar falhas, não requisições, e o `tower_governor` está sem versão nova desde agosto de 2025. A lista de senhas comuns vem do projeto SecLists (licença MIT), filtrada para 12 ou mais caracteres; se o filtro render menos de 3.000 senhas, o plano do bloco 1 escolhe uma lista maior do mesmo projeto.

## 13. Riscos aceitos

| Risco | Por quê |
|---|---|
| Contadores de tentativas zeram quando a API reinicia | Uma só instância na v1; o custo do Argon2id continua valendo |
| Um ataque com muitos IPs ainda consegue atingir o teto por conta (100 falhas em 1 h) | O dono da conta sai do bloqueio redefinindo a senha |
| E-mail na fila se perde se o processo cair | A pessoa pede de novo; uma fila no banco não se justifica agora |
| `__Host-sid` exige `Secure`; o Safari não aceita isso em `http://localhost` | Só afeta desenvolvimento; Chrome, Edge e Firefox aceitam |
| Quem abre um convite descobre se aquele e-mail já tem conta | Só quem recebeu o e-mail tem o token |

## 14. Decisões tomadas

1. **O cadastro pede só o e-mail**, e nome e senha vêm depois do clique no link (4.1).
2. **"Encerrar os outros dispositivos"** mantém o atual conectado; para sair dele também, usa-se Sair (4.4).
3. **Vendas e Leitura não veem a lista de membros** (seção 5).
4. **O endereço da empresa não muda** depois de criado (4.5).
5. **Limite de 5 empresas por Dono**, também depois dos planos da Etapa 6 (4.5).
6. **Remover ou rebaixar alguém cancela os convites pendentes** que essa pessoa criou (4.6).
