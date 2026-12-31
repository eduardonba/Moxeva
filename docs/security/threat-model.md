# Modelagem de ameaças (STRIDE)

Última revisão: 2026-12-30 (Etapa 5, bloco 4: PDF, logo e painel). Revisar a cada módulo novo e sempre que um limite de confiança mudar.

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
| Área da empresa (`/t/{slug}`, `/v1/t/{slug}`) | Autenticada, só para quem participa | 4 |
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
| I | Ler dados de outra empresa (BOLA/IDOR) | Vínculo conferido a cada requisição + filtro na consulta + RLS + 404 igual ao de empresa inexistente | **Impl.** (`tenant_isolation.rs`, `access.rs`, `tenants.e2e.ts`) |
| T | Gravar em outra empresa trocando `tenant_id` no corpo | O corpo não aceita `tenant_id`; RLS `WITH CHECK` | **Impl.** (`tenant_create.rs`, `tenant_isolation.rs`) |
| I | Vazamento de contexto entre requisições na mesma conexão | `set_config(..., true)` (SET LOCAL) | **Impl.** (`tests/api/migrations.rs`, `tenant_context.rs`) |
| I | Contextos de pessoa, de empresa e de link abertos juntos somam as regras do banco e mostram dados de outras empresas | As três variáveis mudam na mesma consulta: definir uma apaga as outras | **Impl.** (`tenant_context.rs`) |
| E | Código novo entra numa empresa sem conferir o vínculo | `TenantContext` não pode ser montado fora do módulo | **Impl.** (exemplo `compile_fail`) |
| T | Usar o endereço para alcançar outra rota da API (`/t/..%2Fme`) | O site só aceita o formato que a API gera | **Impl.** (`params.spec.ts`) |
| T | Ligar um contato ao cliente de outra empresa, por um erro da API | Chave composta por empresa e cliente: o banco recusa | **Impl.** (`records_schema.rs`) |
| I | Descobrir clientes de outra empresa pelo aviso de documento repetido | A unicidade vale só dentro da empresa, e a consulta do repetido também | **Impl.** (`customers.rs`) |
| T | Usar num orçamento o cliente ou o item do catálogo de outra empresa | A API procura só na própria empresa, e a chave composta faz o banco recusar | **Impl.** (`budgets.rs`, `budget_changes.rs`, `budgets_schema.rs`) |
| T | Mandar um total falso, ou aproveitar o arredondamento | A API recalcula tudo a partir das quantidades e dos preços, e o banco confere a última conta | **Impl.** (`budget_changes.rs`, `budgets_schema.rs`) |
| D | Orçamento gigante, ou números que estouram a conta | 200 itens, 20.000 orçamentos por empresa, limite em cada número e no total | **Impl.** (`budget_preview.rs`, `budgets.rs`) |
| I | Ler, na mesma aba, o que outra pessoa deixou por salvar | A cópia leva a conta de quem digitou, e sair da conta a apaga | **Impl.** (`tab-draft.spec.ts`, `budgets.e2e.ts`) |
| E | Tabela nova esquecida sem RLS | Teste que falha se uma tabela não tiver RLS e FORCE nem estiver na lista de exceções | **Impl.** (`identity_schema.rs`) |
| I | Usar, no filtro da auditoria, um registro ou uma pessoa de outra empresa | O registro é procurado só na própria empresa, e a resposta é a mesma de um inventado | **Impl.** (`audit.rs`) |
| T | Mudar ou apagar o histórico de um orçamento | A tabela só aceita inserção, até para a dona dela; um evento só sai com o orçamento | **Impl.** (`budget_events.rs`) |

### 3.3 Permissões
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| E | Usuário altera a própria role | Recusado para qualquer função, até a de Dono; do vínculo, o banco só deixa mudar a função | **Impl.** (`member_changes.rs`, `tenant_isolation.rs`) |
| E | Atribuir permissão que não possui | Só dá funções cujas permissões tem por inteiro, e só mexe em quem tem uma delas. Vale também para convidar, reenviar e cancelar | **Impl.** (`member_changes.rs`, `invitations.rs`) |
| E | Quem perdeu o poder termina uma ação que já tinha começado | A função é lida de novo depois da trava na linha da empresa; os convites em aberto da pessoa são cancelados | **Impl.** (`member_changes.rs`, `invitations.rs`) |
| E | Rota sem verificação de permissão (BFLA) | Acesso declarado em cada rota e exigido pelo tipo dela; um teste chama todas sem sessão, por quem não participa e com cada função | **Impl.** (`access.rs`) |
| E | Função rebaixada ou vínculo perdido continua valendo na sessão aberta | Nada disso fica na sessão: função e permissões vêm do banco a cada requisição | **Impl.** (`tenants.rs`) |
| I | Vendas ou Leitura vigiarem o que os colegas fazem | A auditoria pede `audit.read`, só de Dono e Administrador | **Impl.** (`audit.rs`, `access.rs`) |
| I | O Dono descobrir de onde um membro trabalha, ou quando entra na conta | IP e navegador não são lidos pela consulta; logins e trocas de senha são da pessoa, e não da empresa | **Impl.** (`audit.rs`) |
| D | Encher a auditoria de uma empresa com recusas | No máximo um registro por minuto por pessoa, empresa e permissão; quem não participa não escreve nela | **Impl.** (`tenants.rs`) |
| D | Criar empresas sem fim, ou furar o limite com pedidos simultâneos | Até 5 por Dono, contadas com a linha da pessoa presa. Risco aceito: quem passa a empresa a outra pessoa e sai abre uma vaga; os limites de convite por pessoa e por e-mail contêm o abuso | **Impl.** (`tenant_create.rs`) |
| E | Passar do limite do plano chamando a API direto, ou com pedidos juntos pela última vaga | Conferido na API, com a assinatura da empresa travada: um pedido por vez | **Impl.** (`plan_limits.rs`) |
| E | Quem não é Dono trocar o plano, ou trocar sem rastro | Permissão `billing.manage`, só do Dono; a troca e a auditoria são gravadas juntas, ou nenhuma | **Impl.** (`access.rs`, `subscription.rs`) |
| D | Uma empresa cadastrar muito de uma vez e atrasar as outras, porque a trava faz os cadastros dela andarem um por vez | 300 pedidos por minuto por pessoa. Com 250 cadastros juntos, a consulta de outra empresa esperou até 1,2 s, e nenhuma falhou. **Risco aceito:** várias pessoas juntas podem passar dos 3 s de espera por uma conexão, e a outra empresa veria "tente de novo" | **Impl.**, em parte ([medidas](security-test-results.md)) |
| I | Descobrir o plano ou o tamanho de uma empresa por um convite | Quem ainda não entrou só lê que não há vaga | **Impl.** (`plan_limits.rs`) |
| D | Deixar a empresa sem Dono, também com dois saindo ao mesmo tempo | Donos contados com a linha da empresa presa | **Impl.** (`member_changes.rs`) |

### 3.4 Propostas públicas por link
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| S/I | Adivinhar link | Token de 256 bits; no banco, só o hash e um identificador que não serve sem a chave da API; limite de pedidos por IP | **Impl.** (`proposal_link.rs`, `proposals_schema.rs`) |
| I | Usar link trocado, cancelado ou substituído | Contexto de link no RLS (ADR-0018); a mesma resposta para esses e para um inventado | **Impl.** (`proposal_link.rs`, `proposals.e2e.ts`) |
| I | Ler os valores por um link vencido | Vencida, a proposta só diz a empresa, o número e a data: o documento nem sai do banco. É diferente da resposta de um link inventado de propósito, para o cliente saber que deve pedir outra | **Impl.** (`proposal_link.rs`, `proposals.e2e.ts`) |
| E | Usar o link para ler ou mudar outra coisa da empresa | Direto no banco, o contexto do link só lê a própria proposta, marca a visita e responde uma vez, no prazo | **Impl.** (`proposals_schema.rs`) |
| T | Mudar o que o cliente recebeu ou aprovou | Documento congelado no envio; um gatilho recusa a mudança até para a dona das tabelas | **Impl.** (`proposals_schema.rs`, `proposal_changes.rs`) |
| S | A empresa se passar pelo cliente | A resposta que a empresa registra não tem nome de cliente e aparece como dela, também para ele; quem é da empresa não responde pelo link | **Impl.** (`proposals_schema.rs`, `proposal_link.rs`) |
| T | Responder duas vezes, ou enquanto sai outra versão | Uma só atualização no banco, que confere de novo situação e prazo depois da espera | **Impl.** (`proposal_link.rs`) |
| I | O link vazar por logs, auditoria, `Referer`, erros ou prévia de mensagem | Token no corpo dos pedidos à API; `Referrer-Policy: strict-origin`; prévia só com o nome da empresa. **Falta na Etapa 7:** o proxy de produção não pode gravar o caminho de `/p/` nos logs de acesso | **Impl.**, menos o proxy (`tests/logs.rs`, `proposals.e2e.ts`) |
| I | O link repassado mostrar dados pessoais | CPF pela metade; observações e motivo da recusa só para a equipe | **Impl.** (`document.rs`, `proposal_link.rs`) |
| R | Cliente nega ter aprovado | Evento imutável com data, nome informado, hash do IP, UA e o documento aprovado. É um aceite comercial, e a página diz isso | **Impl.** (`proposal_link.rs`) |
| I | Indexação por buscadores | `noindex` na página e no header | **Impl.** (`hooks.server.spec.ts`) |

### 3.5 Área administrativa
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| E | Usuário comum chega à administração | Acesso só por comando no servidor; 404 para todos os outros; rotas, sessão e conexão ao banco separadas; o proxy do navegador não chega a ela | **Impl.** (`platform_access.rs`, `platform_command.rs`, `proxy.spec.ts`) |
| I | Descobrir quem administra, ou que a administração está ligada | A resposta é a de um endereço que não existe, em qualquer pedido, também no limite de pedidos e com a API ou o banco fora do ar; a empresa só lê "Moxeva". O endereço `/admin` aparece no JavaScript público do site: o que se esconde é o conteúdo e quem o usa | **Impl.** (`platform_access.rs`, `platform_tenants.rs`, `hooks.spec.ts`, `hooks.server.spec.ts`, `platform.e2e.ts`) |
| S | Sessão da administração roubada | Senha de novo, 30 minutos e 8 horas; cookie próprio, que não vale sem a sessão comum que o abriu. **Falta na Etapa 7:** o segundo fator. Até lá, a API se recusa a iniciar com a administração em produção | **Impl.**, menos o segundo fator (`platform_access.rs`, `shared/config.rs`) |
| S | Adivinhar a senha a partir de uma sessão comum roubada | Cinco erros em 15 minutos por pessoa, cada um registrado | **Impl.** (`platform_access.rs`) |
| I | Uma falha na administração expor clientes, valores ou propostas | O banco não dá essas colunas à role `app_admin`, e um teste percorre todas | **Impl.** (`platform_schema.rs`) |
| R | Ação sem rastro | Registro na mesma transação: sem ele, nada acontece. Abrir a página de uma empresa também é registrado | **Impl.** (`platform_tenants.rs`, `suspension.rs`) |
| E | Uma empresa suspensa mudar algo por uma rota esquecida, um pedido já em andamento, um convite ou um link | Recusa pelo método, no ponto que confere a permissão, e de novo por gatilho em cada tabela | **Impl.** (`suspension.rs`, `platform_schema.rs`) |
| I | O cliente ou o convidado descobrir que a empresa está suspensa | O link responde como um inventado; o convite só diz que não é possível entrar agora | **Impl.** (`suspension.rs`, `platform.e2e.ts`) |
| I | A empresa saber de um pedido judicial pela tela | Suspensa por esse motivo, ela vê a suspensão sem o motivo, na faixa, na auditoria e na API. O que o Moxeva pode ou deve contar é pergunta para um advogado | **Impl.** (`suspension.rs`) |

### 3.6 Exportação de documentos (PDF), logo e painel
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| I | Exportar documento de outra empresa | Mesma autorização da leitura, antes de gerar. Pelo link, só a própria proposta, e nada se ela venceu ou o link não vale | **Impl.** (`pdf.rs`, `proposal_link.rs`) |
| D | Gerar PDFs enormes em massa | Até 200 itens e textos limitados; 2 gerações ao mesmo tempo, espera de até 5 s e depois 503; 20 por minuto por pessoa e 10 por IP no link. O Typst não deixa interromper uma geração: a vaga só volta quando ela termina, e ninguém segura conexão do banco enquanto espera | **Impl.** (`shared/pdf.rs`, `pdf.rs`, `proposal_link.rs`) |
| I/E | Texto digitado vira código do modelo, ou o modelo acessa arquivos ou rede | O texto entra só como dado, sem `eval`; o gerador só conhece o modelo, as fontes embutidas e a logo daquele documento | **Impl.** (`crates/documents/src/tests.rs`) |
| I | Dados de um documento ficarem na memória do gerador | O que o Typst guardou é apagado depois de cada PDF | **Impl.** (`crates/documents/src/tests.rs`) |
| R | Exportar sem deixar rastro | A exportação pela empresa é registrada antes de o arquivo sair; se o registro falha, o PDF não sai. A baixada pelo link não é registrada | **Impl.** (`pdf.rs`) |
| S | Passar adiante o PDF de uma proposta que não vale mais | O PDF baixado pela equipe diz se ela foi aprovada, recusada, cancelada ou venceu. Um PDF baixado antes disso não muda | **Impl.** (`pdf.rs`), em parte |
| T/E | Arquivo malicioso enviado como logo | Tipo conferido pelo conteúdo, só PNG e JPEG; SVG recusado; a imagem é refeita pela API, sem metadados nem nada escondido | **Impl.** (`tenants/logo.rs`, `tenant_logo.rs`) |
| D | Imagem pequena no envio e enorme na memória | Até 1 MB e 4.000 × 4.000 pixels, conferidos no cabeçalho antes de abrir; limite de memória; uma por vez; 10 trocas por hora em cada empresa | **Impl.** (`tenants/logo.rs`, `tenant_logo.rs`) |
| I | O painel somar números de outra empresa | Consulta filtrada e RLS, como nas listas | **Impl.** (`dashboard.rs`, `tenant_isolation.rs`) |

### 3.7 Gestão de usuários
| STRIDE | Ameaça | Mitigação | Status |
|---|---|---|---|
| T | Convite reutilizado ou usado por outra pessoa | Link de 256 bits, só o hash no banco, 7 dias, uso único mesmo com pedidos simultâneos, e aceito só pelo e-mail convidado | **Impl.** (`invitation_accept.rs`) |
| S | Criar conta com o e-mail de outra pessoa a partir do convite | O link só chega à caixa daquele e-mail, e quem já tem conta precisa entrar nela | **Impl.** (`invitation_accept.rs`) |
| I | Descobrir quem tem conta convidando | Resposta e mensagem iguais com ou sem conta. Só quem tem o link vê se o e-mail convidado já tem uma | **Impl.** (`invitations.rs`) |
| I | Link do convite em resposta, log, auditoria ou cabeçalho `Referer` | O link só existe no e-mail; a página manda só a origem para outros sites | **Impl.** (`invitations.rs`, `tests/logs.rs`, `hooks.server.spec.ts`) |
| D | Usar convites para encher a caixa de alguém, também com várias empresas | Por hora: 20 por empresa, 3 por e-mail em cada empresa e, somando as empresas, 40 por quem convida e 20 por e-mail; 50 em aberto; assunto fixo | **Impl.** (`invitations.rs`) |
| I | Membro removido continua com acesso | O vínculo é conferido a cada requisição, então sem ele a seguinte já recebe 404 | **Impl.** (`member_changes.rs`, `members.e2e.ts`) |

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
| Quem administra uma empresa descobre se um e-mail participa **dela** ao convidá-lo | Essa pessoa já vê a lista de membros | Se surgir uma função que convida sem ver a lista |
| Quem cria uma empresa com o nome de outra percebe, pelo sufixo do endereço, que o endereço simples já existe | Endereços únicos sempre revelam isso; não mostra de quem é, e cada pessoa só pode criar 5 | Se os endereços virarem públicos |
| Senhas das roles do banco em variáveis de ambiente no ambiente local | Apenas desenvolvimento; produção usará Docker secrets | Etapa 7 |
| A administração alcança, no banco, nome e e-mail de qualquer conta | `users` não tem RLS, e a busca pelo e-mail do Dono precisa dela. A API só devolve os dos Donos | Se a administração for usada por mais gente |
| Um Dono rebaixado no instante em que troca o plano ainda consegue trocar | A janela é de milissegundos, nada é cobrado e a troca fica na auditoria com o nome dele. Convites e membros, que dão poder a alguém, conferem a função de novo depois da trava | Quando houver cobrança de verdade |
