# Resultados de testes de segurança

Registro cronológico do que foi executado, onde e com qual resultado. Só entra aqui o que **de fato rodou**; o que está apenas configurado aparece como pendente.

## 2026-12-25 — Etapa 5, bloco 1 (clientes e catálogo), ambiente local Windows

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Banco — isolamento | Uma empresa não lê, altera, apaga nem insere clientes, contatos ou itens de outra | `tenant_isolation.rs` | Passou |
| Banco — regras próprias | Contato só aponta para cliente da mesma empresa; cadastro não muda de empresa; pessoa só tem CPF e empresa só tem CNPJ | `records_schema.rs` | Passou |
| API — autorização | Todas as rotas novas sem sessão (401), por quem não participa (404) e com cada uma das 4 funções: Vendas só lê o catálogo, e Leitura não muda nada | `access.rs`, `catalog.rs` | Passou |
| API — enumeração | Cadastro de outra empresa, inexistente e identificador malformado têm a mesma resposta | `customers.rs`, `customer_contacts.rs`, `catalog.rs` | Passou |
| API — documentos | CPF e CNPJ com dígito errado são recusados, inclusive o CNPJ com letras; o repetido é recusado também com dois pedidos ao mesmo tempo | testes unitários, `customers.rs` | Passou |
| API — concorrência | Com duas edições ao mesmo tempo, só uma vale; a outra recebe o que está salvo | `customer_changes.rs`, `catalog.rs` | Passou |
| API — dados pessoais | A auditoria guarda só os nomes dos campos dos clientes, e o que se busca não vai para o log em nenhum nível | `customer_changes.rs`, `tests/logs.rs` | Passou |
| API — auditoria | Se o registro falha, a mudança é desfeita | `customer_changes.rs`, `catalog.rs` | Passou |
| API — abuso | 10.000 clientes, 10 contatos em cada um e 5.000 itens por empresa; tamanho máximo em todos os campos | `customers.rs`, `customer_contacts.rs`, `catalog.rs` | Passou |
| Clientes e catálogo de ponta a ponta | 13 cenários novos, com navegador, site compilado, API e banco reais: a vida de um cliente e de um item, duas abas editando, cadastro repetido, cada função, outra empresa, uso pelo teclado, uso sem JavaScript e acessibilidade nos dois temas com nome de 120 letras | Playwright, `tests/accounts` | Passou após correção (achado 6) |
| Testes dos testes | 22 proteções quebradas de propósito, uma por vez: 17 no código da API e 5 no banco de testes. Todas foram percebidas, e as rodadas de controle, sem quebra, passaram inteiras | Scripts temporários | Passou |
| Suítes | 287 testes da API, 736 do Vitest (481 de servidor, 255 de componentes), 50 cenários de contas, empresas, membros, clientes e catálogo e 17 E2E sem a API; Clippy, `svelte-check`, Prettier e ESLint sem avisos | `cargo test`, `vitest`, Playwright | Passou |

**Tempos do banco com 10.000 clientes.** A meta é 50 ms. Com a máquina livre, em três rodadas: contar com uma busca levou de 8 a 11 ms; a primeira página, até 0,4 ms; a última, de 18 a 20 ms; e buscar entre 5.000 itens do catálogo, de 4 a 9 ms. A última página cresce com a carga da máquina: com outra verificação pesada rodando junto, uma medição chegou a 63 ms. São tempos do banco, com os dados já em memória.

**JavaScript inicial (gzip)**

| Rota | Arquivos JS | JS inicial (gzip) | Etapa 4, bloco 3 |
|---|---:|---:|---:|
| `/` | 23 | 65,5 KB | 64,9 KB |
| `/entrar` | 37 | 93,9 KB | 95,8 KB |
| `/cadastro` | 37 | 93,4 KB | 95,2 KB |
| `/recuperar-senha` | 37 | 93,4 KB | 95,3 KB |
| `/convite` | 41 | 96,2 KB | 97,9 KB |
| `/conta` | 44 | 132,1 KB | 130,9 KB |
| `/conta/seguranca` | 50 | 142,3 KB | 140,8 KB |
| `/empresas` | 46 | 121,4 KB | 120,7 KB |
| `/empresas/nova` | 44 | 132,0 KB | 130,8 KB |
| `/t/[slug]` | 43 | 134,5 KB | 130,9 KB |
| `/t/[slug]/clientes` | 52 | 155,3 KB | — |
| `/t/[slug]/clientes/novo` | 57 | 164,6 KB | — |
| `/t/[slug]/clientes/[id]` | 59 | 168,2 KB | — |
| `/t/[slug]/clientes/[id]/editar` | 57 | 164,5 KB | — |
| `/t/[slug]/catalogo` | 52 | 155,0 KB | — |
| `/t/[slug]/catalogo/novo` | 59 | 165,1 KB | — |
| `/t/[slug]/catalogo/[id]` | 64 | 170,0 KB | — |
| `/t/[slug]/membros` | 58 | 167,6 KB | 162,7 KB |
| `/t/[slug]/configuracoes` | 51 | 158,8 KB | 154,3 KB |

As páginas públicas continuam abaixo de 100 KB. A do convite tinha passado do limite durante o bloco, com 101,5 KB, porque carregava as regras dos campos de cliente. Essas regras foram para um arquivo separado, e o rótulo dos campos deixou de usar uma biblioteca; por isso as páginas públicas ficaram menores do que antes.

### Achados

Todos foram corrigidos. Os cinco primeiros vieram da revisão independente, feita por dois revisores, que não encontrou problema crítico nem forma de alcançar dados de outra empresa.

1. **No catálogo, buscar `1/4` achava também `14`.** A busca ignorava a pontuação, o que serve para CPF e telefone, mas não para medidas.
2. **Sem JavaScript, excluir um cliente não perguntava antes.** Num celular lento, um toque apagaria o cliente com todos os contatos.
3. **Um CPF digitado também no telefone quebrava a lista no celular.**
4. **Ao trocar pessoa por empresa, o erro do documento continuava na tela**, mesmo já não valendo.
5. **Texto colado com caracteres invisíveis era recusado sem que a pessoa visse o motivo.** Nos campos opcionais, eles agora são retirados.
6. **Depois de uma busca pelo teclado, o foco saía do campo.** O atributo que o mantinha mudou de nome no SvelteKit 3 e não avisa na versão compilada.

### Ainda não executado

Igual ao bloco 1 da Etapa 4: as ferramentas do CI (`cargo audit`, `cargo-deny`, Gitleaks, Semgrep, CodeQL e Trivy) nunca rodaram, porque ainda não há repositório no GitHub, e o Docker e o envio real de e-mail não foram testados.

## 2026-12-24 — Etapa 4, bloco 3 (membros e convites), ambiente local Windows

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| API — poder | Ninguém muda a própria função, concede mais do que tem nem mexe em quem tem mais; Administrador não toca em Dono | `member_changes.rs`, `invitations.rs` | Passou |
| API — último Dono | Não sai, não é removido nem rebaixado, também com dois Donos agindo ao mesmo tempo | `member_changes.rs` | Passou |
| API — perda de acesso | Quem é removido ou rebaixado perde o poder no pedido seguinte, e no que já esperava na fila; os convites que a pessoa mandou são cancelados | `member_changes.rs` | Passou |
| API — convites | Usado, vencido, cancelado e inventado têm a mesma resposta; só a conta do e-mail convidado aceita; dois aceites ao mesmo tempo criam um vínculo só | `invitation_accept.rs` | Passou |
| API — segredos | O link não aparece em resposta, auditoria nem log | `invitations.rs`, `tests/logs.rs` | Passou |
| API — abuso | Limites por empresa, por e-mail, por quem convida e por e-mail somando as empresas; até 50 em aberto | `invitations.rs` | Passou após correção (achado 1) |
| API — auditoria | Se o registro falha, a mudança é desfeita e nenhum e-mail sai | `member_changes.rs` | Passou |
| Banco — convites | Quem tem o link lê só o próprio convite e não grava nada; uma empresa não alcança convites de outra | `tenant_isolation.rs` | Passou |
| Web — link | A página do convite manda só a origem no `Referer`; o caminho e o link não saem | `hooks.server.spec.ts` | Passou |
| Membros e convites de ponta a ponta | 13 cenários novos, com navegador, site compilado, API e banco reais: convidar quem tem e quem não tem conta, link reenviado, cancelado e usado, perder o acesso com a página aberta, último Dono, uso pelo teclado, uso sem JavaScript e acessibilidade nos dois temas | Playwright, `tests/accounts` | Passou após correção (achados 5 a 7) |
| Testes dos testes | 21 proteções quebradas de propósito, uma por vez: 19 no código da API, uma no banco e uma no site. Todas foram percebidas, e a rodada de controle, sem quebra, passou inteira | Scripts temporários | Passou |
| Suítes | 231 testes da API, 544 do Vitest (356 de servidor, 188 de componentes), 37 cenários de contas, empresas e membros e 17 E2E sem a API; Clippy, `svelte-check`, Prettier e ESLint sem avisos | `cargo test`, `vitest`, Playwright | Passou |

**Consultas por visita.** Listar os membros ou os convites faz 2 consultas até conferir a permissão, sem contar a abertura da transação: a da sessão e a do vínculo. É o mesmo que abrir a empresa. Depois disso, a lista de membros faz mais três, e a de convites, duas.

**Índices.** Com 30.000 convites em 1.000 empresas, abrir um pelo link usa o índice do hash e leva 0,05 ms, e a lista dos convites em aberto de uma empresa leva 0,2 ms. Ler as 300 pessoas de uma empresa leva 0,8 ms, e ordenar 300 nomes pelo português, 0,6 ms (13 ms na primeira vez em cada conexão). São tempos do banco, com os dados já em memória.

**JavaScript inicial (gzip)**

| Rota | Arquivos JS | JS inicial (gzip) | Bloco 2 |
|---|---:|---:|---:|
| `/` | 23 | 64,9 KB | 64,3 KB |
| `/entrar` | 35 | 95,8 KB | 97,1 KB |
| `/cadastro` | 35 | 95,2 KB | 93,4 KB |
| `/recuperar-senha` | 35 | 95,3 KB | 93,4 KB |
| `/convite` | 38 | 97,9 KB | — |
| `/conta` | 42 | 130,9 KB | 129,0 KB |
| `/conta/seguranca` | 47 | 140,8 KB | 141,0 KB |
| `/empresas` | 44 | 120,7 KB | 107,6 KB |
| `/empresas/nova` | 42 | 130,8 KB | 128,5 KB |
| `/t/[slug]` | 42 | 130,9 KB | 128,7 KB |
| `/t/[slug]/membros` | 53 | 162,7 KB | — |
| `/t/[slug]/configuracoes` | 47 | 154,3 KB | 151,1 KB |

As páginas públicas continuam abaixo de 100 KB; a do convite é a mais próxima do limite, com 97,9 KB. As páginas atrás do login passam dele, e o limite não vale para elas.

### Achados

Todos foram corrigidos. Os quatro primeiros vieram da revisão independente, que não encontrou problema crítico nem forma de alcançar dados de outra empresa. Os outros apareceram na primeira rodada de ponta a ponta.

1. **Os limites de convite contavam por empresa.** Com várias empresas, uma pessoa conseguia encher a caixa de outra. Agora dois limites somam todas.
2. **Uma ação na segunda página da lista voltava para a primeira.**
3. **Um nome comprido saía da janela de confirmação no celular.**
4. **A recusa aparecia fora da tela** em listas longas, e parecia que tinha dado certo.
5. **Membros às vezes abria com erro.** A página faz dois pedidos ao mesmo tempo, e só uma conexão com o banco ficava pronta; abrir a outra passava do limite de 3 segundos. Agora são quatro.
6. **Quem clicava em "Entrar para aceitar" antes de o JavaScript carregar perdia o convite.** O caminho de volta saía relativo do servidor, e o login o recusava por segurança.
7. **A confirmação aparecia duas vezes** quando o envio era feito antes de o JavaScript carregar.

### Ainda não executado

Igual ao bloco 1: as ferramentas do CI (`cargo audit`, `cargo-deny`, Gitleaks, Semgrep, CodeQL e Trivy) nunca rodaram, porque ainda não há repositório no GitHub, e o Docker e o envio real de e-mail não foram testados.

## 2026-12-24 — Etapa 4, bloco 2 (empresas e isolamento), ambiente local Windows

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Banco — isolamento | Direto no banco, como `app_user`: no contexto de uma empresa não se lê, altera, apaga nem insere nada de outra; sem contexto, nada aparece. Tabela nova com `tenant_id` e sem caso de teste reprova | `tenant_isolation.rs`, `identity_schema.rs` | Passou |
| Banco — privilégios | A aplicação só altera o nome da empresa, e não altera nem apaga vínculos | `tenant_isolation.rs` | Passou |
| API — contexto | Contexto de pessoa e de empresa nunca ficam abertos juntos, nem sobram para a requisição seguinte na mesma conexão | `tenant_context.rs`, `migrations.rs` | Passou |
| API — autorização | Toda rota chamada sem sessão (401), por quem não participa (404) e com cada uma das 4 funções; mudança de função e perda do vínculo valem na requisição seguinte | `access.rs`, `tenants.rs` | Passou |
| API — enumeração | Empresa alheia, inexistente e endereço malformado têm a mesma resposta | `tenants.rs` | Passou |
| API — corpo | `tenant_id` e função enviados pelo cliente são recusados | `tenant_create.rs`, `tenants.rs` | Passou |
| API — concorrência | Pedidos simultâneos não passam de 5 empresas por Dono | `tenant_create.rs` | Passou |
| API — auditoria | Criação, renomeação e recusa por permissão ficam na trilha da empresa certa; quem não participa não escreve nela | `tenant_create.rs`, `tenants.rs` | Passou |
| Web — endereço | `/t/..%2Fme` e outros formatos inválidos viram 404 no site, sem chamar a API | `params.spec.ts` | Passou |
| Web — permissão | Sem permissão, abrir as configurações pelo endereço ou enviar o formulário dá 403 | `page.server.spec.ts`, `tenants.rs` | Passou |
| Empresas de ponta a ponta | 8 cenários novos, com navegador, site compilado, API e banco reais: primeira empresa, duas abas em empresas diferentes, criar numa aba sem desconectar a outra, empresa alheia, troca pelo teclado, uso sem JavaScript, links que não abrem outra empresa ao passar o mouse, e acessibilidade nos dois temas com nome de 80 letras | Playwright, `tests/accounts` | Passou |
| Testes dos testes | 30 proteções quebradas de propósito, uma por vez: 17 no código da API, 10 no banco e 3 no site. 28 foram percebidas de primeira. As duas que escaparam (banco aceitando mudar vínculos; menu de empresas carregando ao passar o mouse) ganharam um teste ou uma correção no teste, e agora são percebidas | Scripts temporários | Passou após as correções |
| Suítes | 171 testes da API, 407 do Vitest (277 de servidor, 130 de componentes), 24 cenários de contas e empresas e 17 E2E sem a API; Clippy, `svelte-check`, Prettier e ESLint sem avisos | `cargo test`, `vitest`, Playwright | Passou |

**Consultas por visita.** Abrir uma empresa (`GET /v1/t/{slug}`) faz 2 consultas até conferir a permissão, sem contar a abertura da transação: uma para a sessão e outra para a empresa, a função e as permissões. Depois disso, uma terceira guarda a última empresa aberta, e só grava se ela mudou.

**Índices.** Com 3.000 empresas e 300 pessoas, cada uma em 20 empresas, a consulta do vínculo usa o índice por pessoa (`tenant_memberships_user_idx`) e leva 0,4 ms; a lista de empresas da pessoa leva 0,5 ms. São tempos do banco, com os dados já em memória.

**JavaScript inicial (gzip)**

| Rota | Arquivos JS | JS inicial (gzip) | Bloco 1 |
|---|---:|---:|---:|
| `/` | 22 | 64,3 KB | 63,5 KB |
| `/entrar` | 32 | 97,1 KB | 96,1 KB |
| `/cadastro` | 32 | 93,4 KB | 92,4 KB |
| `/recuperar-senha` | 32 | 93,4 KB | 92,5 KB |
| `/conta` | 39 | 129,0 KB | 125,9 KB |
| `/conta/seguranca` | 43 | 141,0 KB | 137,9 KB |
| `/empresas` | 35 | 107,6 KB | — |
| `/empresas/nova` | 39 | 128,5 KB | — |
| `/t/[slug]` | 40 | 128,7 KB | — |
| `/t/[slug]/configuracoes` | 44 | 151,1 KB | — |

As páginas públicas continuam abaixo de 100 KB, mas `/entrar` está a 3 KB do limite. As páginas atrás do login passam dele, e o limite não vale para elas.

### Achados

O primeiro apareceu na conferência antes da revisão, o segundo, nas quebras de propósito, e os outros, na revisão independente, que não encontrou problema crítico nem forma de alcançar dados de outra empresa. Todos foram corrigidos.

1. **Passar o mouse sobre outra empresa a registrava como a última aberta.** O site carrega a página ao passar o mouse, e abrir uma empresa grava a última usada. Os links de empresa agora só carregam no clique.
2. **Nenhum teste percebia o banco aceitando mudar vínculos.** Ganhou um, `vinculo_nao_muda_nem_some`.
3. **Uma aba aberta não ficava sabendo de empresas criadas ou renomeadas em outra**, nem de outra pessoa ter entrado no mesmo navegador. Os dados da pessoa agora são relidos a cada página.
4. **A última empresa aberta dependia de uma barreira só.** Com a regra do banco afrouxada de propósito, `/v1/me` mostrava o endereço de uma empresa que a pessoa já tinha deixado. Agora a consulta também confere o vínculo.
5. **Salvar depois de perder o acesso dizia "tente de novo".** Agora diz que não há mais acesso.
6. **Nomes com acento ficariam fora de ordem na imagem do Docker.** A ordem do português passou para a consulta.

### Ainda não executado

Igual ao bloco 1: as ferramentas do CI (`cargo audit`, `cargo-deny`, Gitleaks, Semgrep, CodeQL e Trivy) nunca rodaram, porque ainda não há repositório no GitHub, e o Docker não foi testado.

## 2026-12-23 — Etapa 4, bloco 1 (contas e sessões), ambiente local Windows

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| API — enumeração | Cadastro, login e recuperação respondem igual com e sem conta; a resposta do cadastro sai antes de procurar a conta, e o login sem conta também passa pelo hash | `signup.rs`, `login.rs`, `password.rs` | Passou |
| API — tokens | Link usado, vencido ou inventado tem a mesma resposta; o de recuperação vale 30 minutos e uma vez | `signup.rs`, `password.rs` | Passou |
| API — sessões | Vencida por inatividade ou idade, encerrada, inventada ou com token trocado recebe 401; trocar a senha mantém só o dispositivo atual, com token novo | `sessions.rs`, `login.rs`, `password.rs` | Passou |
| API — força bruta | O 11º erro recebe 429 e outro IP ainda entra na mesma conta; terceiros não esgotam a recuperação de senha de ninguém; encher um limite não desliga os outros | `login.rs`, `password.rs`, `rate_limit.rs` | Passou após correção (achados 1 e 2) |
| API — segredos | Nenhuma senha ou token nos logs capturados no nível mais detalhado | `tests/logs.rs` | Passou |
| Banco — auditoria | Nem a role da aplicação nem o dono da tabela alteram ou apagam registros | `identity_schema.rs` | Passou |
| Web — configuração | Com origem `https`, o servidor compilado se recusa a iniciar sem `ADDRESS_HEADER` e inicia com ele | `node build`, `client-address.spec.ts` | Passou |
| Contas de ponta a ponta | 16 cenários com navegador, site compilado, API e banco reais: ciclo completo da conta, dispositivos, limites, atributos do cookie, volta segura depois do login, uso sem JavaScript e acessibilidade nos dois temas. Nenhuma violação de CSP | Playwright, `tests/accounts` | Passou após correção (achado 10) |
| Testes dos testes | 36 proteções quebradas de propósito, uma por vez. 35 foram percebidas; a que escapou (limite sem espaço deixar passar sem contar) ganhou um teste, que a percebe | Script temporário sobre `cargo test` | Passou após o teste novo |
| Dependências — web | Sem vulnerabilidades conhecidas | `pnpm audit` | Passou |
| API — disponibilidade | Sem conexão livre com o banco, o login responde 503 ("servidor ocupado"), e não 500; depois de uma pausa, a conexão é reposta sem esperar uma visita | `login.rs`, `db_pool.rs` | Passou após correção (achados 9 e 11) |
| Suítes | 119 testes da API, 342 do Vitest (238 de servidor, 104 de componentes) e os 15 E2E da Etapa 3; Clippy, `svelte-check`, Prettier e ESLint sem avisos | `cargo test`, `vitest`, Playwright | Passou |

**Tempo do login** (build de release, 50 pedidos de cada tipo, duas rodadas). O custo inicial do Argon2id, 19 MiB, dava mediana de cerca de 50 ms, abaixo da meta de 100 a 500 ms da spec; passou para 46 MiB.

| Pedido | Mediana | p95 |
|---|---:|---:|
| Login certo | 119 ms | 496 a 538 ms |
| Senha errada | 112 a 121 ms | 369 a 445 ms |
| E-mail sem conta | 120 a 123 ms | 384 a 469 ms |

A mediana está na meta; o p95 do login certo passou dela numa das rodadas. Vinte logins simultâneos terminaram em 1,2 a 1,7 s, todos com sucesso. É preciso medir de novo no servidor de produção.

**JavaScript inicial (gzip).** O medidor não contava o motor do SvelteKit, carregado sob demanda. Corrigido, estes valores substituem os da Etapa 3:

| Rota | Arquivos JS | JS inicial (gzip) |
|---|---:|---:|
| `/` | 21 | 63,5 KB |
| `/entrar` | 30 | 96,1 KB |
| `/cadastro` | 30 | 92,4 KB |
| `/recuperar-senha` | 30 | 92,5 KB |
| `/conta` | 34 | 125,9 KB |
| `/conta/seguranca` | 38 | 137,9 KB |
| `/dev/ui` | 37 | 157,6 KB |

As páginas públicas ficam abaixo do limite de 100 KB. As da conta ficam acima, e o limite não vale para elas.

### Achados

Os sete primeiros são da revisão independente. Todos foram corrigidos, com testes.

1. **Terceiros podiam impedir a recuperação de senha.** Cadastro e recuperação dividiam 3 mensagens por hora por e-mail. Agora os limites são separados.
2. **Encher a tabela de tentativas desligava os limites.** Sem espaço, tentativas novas não eram contadas. Agora cada limite tem espaço próprio e sai o contador com menos tentativas.
3. **Atrás de um proxy, todos os visitantes teriam o mesmo endereço** e dividiriam os limites. Agora o web não inicia em `https` sem `ADDRESS_HEADER`.
4. **A API conferia uma origem que o próprio BFF escrevia.** Agora recebe a que o navegador enviou.
5. **Nenhum teste cobria o tempo de resposta igual com e sem conta.** A proteção existia; ganhou dois testes.
6. **Sair com o limite do endereço esgotado não encerrava a sessão no servidor.** Agora encerrar vem antes do limite.
7. **Uma resposta atrasada podia apagar o cookie de uma sessão nova.** O site não apaga mais o cookie recusado.
8. **A biblioteca de validação copia o valor recusado para dentro do erro**, inclusive a senha. `Secret` passou a sair oculto também ao serializar.
9. **Com todas as conexões do banco ocupadas, a API respondia 500.** Apareceu uma vez em 20 logins simultâneos, na API de desenvolvimento com o disco lento. A causa foi deduzida do código e reproduzida num teste, não capturada naquele momento. Agora responde 503, e a tela pede para tentar de novo.
10. **A confirmação sumia para quem clicava antes de o JavaScript carregar.** O nome, a senha ou o dispositivo mudava, mas a tela não dizia nada. Agora a confirmação aparece na própria página.
11. **Depois de uma pausa, a primeira ação recebia "servidor ocupado".** A API fechava a última conexão com o banco após 10 minutos sem uso, e abrir outra passava do limite de 3 segundos com o disco ocupado. Agora o pool mantém uma conexão pronta.

**Falhas que eram dos testes.** Nesta máquina, com o HD ocupado, os primeiros cenários estouravam o prazo. Os rastros mostraram o tempo gasto no primeiro uso do navegador e dos servidores: com o disco livre, o mesmo primeiro cadastro leva 116 ms. Um aquecimento passou a rodar antes, os cenários de contas rodam um por vez e os dois mais longos têm prazo triplo. O coletor de violações de CSP também não esperava a própria instalação.

### Ainda não executado

`cargo audit`, `cargo-deny`, Gitleaks, Semgrep, CodeQL e Trivy estão no CI, que nunca rodou porque ainda não há repositório no GitHub. O Docker também não foi testado.

## 2026-12-22 — Etapa 3, correções da revisão final, ambiente local Windows

Cada correção tem um teste que falhou antes e passou depois.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Web — integridade de dados | Campo de dinheiro: Enter envia o valor da tela; valor trocado por fora aparece; texto inválido é marcado e nunca vira campo vazio | `money-input.svelte.spec.ts` | Passou |
| Web — disponibilidade | Paginação com lista vazia ou página fora do intervalo não derruba a tela | `pagination.svelte.spec.ts`, `pagination.spec.ts` | Passou |
| Web — disponibilidade | Menu com título abre sem erro | `overlays.svelte.spec.ts`, `catalog.e2e.ts` | Passou |
| Web — responsivo | Empresa com 200 caracteres cortada a 375 px (antes a página ia a 1588 px); tema acessível no menu do celular | `layout.svelte.spec.ts` | Passou |
| Web — tabela | Cabeçalho fixo, ordenação anunciada, linha selecionada, estados vazio e carregando, rolagem pelo teclado | `table.svelte.spec.ts` | Passou |
| Web — acessibilidade | Área logada (`/dev/ui/shell`) sem violações WCAG A e AA nos dois temas, em 1280, 800 e 375 px e com o menu aberto. Até aqui o axe só cobria `/dev/ui` | axe, `catalog.e2e.ts` | Passou |
| Web — suítes | 234 testes Vitest e 14 E2E; `svelte-check`, Prettier e ESLint sem avisos | `vitest --run`, Playwright | Passou |

**JavaScript inicial (gzip):** `/` 63,6 KB (+0,1) e `/dev/ui` 142,0 KB (+2,9). O aumento do catálogo vem dos novos estados da tabela e dos exemplos deles; estes valores passam a ser a referência.

## 2026-12-21 — Etapa 3 (Design System), ambiente local Windows

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Web — CSP | Sonda no build de produção: as únicas violações eram de atributos `style` (anunciador do SvelteKit e inputs ocultos do bits-ui); nenhuma de script ou bloco `<style>` | Playwright contra `node build` (Tarefa 1) | Confirmou a condição da ADR-0016 |
| Web — CSP | Diretivas: `script-src` e `style-src` sem `unsafe-inline`/`unsafe-eval`; `style-src-attr 'unsafe-inline'`; `frame-ancestors 'none'` | `home.e2e.ts` | Passou |
| Web — CSP | Nenhuma violação na página inicial e no catálogo com diálogo, lista e toast abertos | `csp.e2e.ts`, `catalog.e2e.ts` | Passou |
| Web — acessibilidade | Catálogo completo sem violações WCAG 2.0/2.1/2.2 A e AA nos temas claro e escuro | axe (`@axe-core/playwright`), `catalog.e2e.ts` | Passou após correção (achado 1) |
| Web — contraste | Todos os pares de texto e borda dos tokens com o mínimo exigido (4,5:1 texto, 3:1 elementos gráficos) nos dois temas | Vitest, `tokens.spec.ts` | Passou |
| Web — movimento | Durações zeradas com `prefers-reduced-motion: reduce` | `tokens.spec.ts`, `catalog.e2e.ts` | Passou |
| Web — responsivo | Área logada sem rolagem horizontal em 375, 768 e 1280 px; título de 200 caracteres cortado a 375 px | `catalog.e2e.ts`, `layout.svelte.spec.ts` | Passou |
| Web — tema | HTML já chega com `data-theme` do cookie (sem script, sem piscar); escolha persiste após recarregar | `theme.e2e.ts` | Passou |
| Web — exposição | `/dev/ui` e `/dev/ui/shell` retornam 404 no build de produção | `theme.e2e.ts` | Passou |
| Web — estilos | Nenhuma cor literal, classe de paleta do Tailwind ou variante `dark:` fora dos tokens | `no-raw-styles.spec.ts` | Passou (pegou um hex num comentário; corrigido) |
| Web — tipos e lint | `svelte-check`, Prettier e ESLint com regras de tipo | `pnpm run check`, `pnpm run lint` | Passou (0 erros, 0 avisos) |
| Web — suítes | 213 testes Vitest (servidor e componentes no Chromium) e 12 E2E | `vitest --run`, `pnpm run test:e2e` | Passou |

**Orçamento de JavaScript inicial (referência).** Primeira medição, `pnpm run build` e `pnpm run bundle:report`; ultrapassar estes valores exige justificativa (design, seção 8):

| Rota | Arquivos JS | JS inicial (gzip) |
|---|---:|---:|
| `/` | 12 | 63,5 KB |
| `/dev/ui` | 15 | 139,1 KB |

O gráfico (LayerChart) fica fora desses números: é um chunk de 251 KB (sem gzip) carregado sob demanda, e nenhum chunk estático das rotas contém código dele (verificado no build, Tarefa 12).

### Achados

1. **Contraste da descrição do alerta.** O axe mediu o texto da descrição do alerta de sucesso, no tema claro, abaixo de 4,5:1: o componente aplicava `opacity-90` sobre um par de cores medido sem opacidade. Corrigido removendo a opacidade.
2. **`aria-label` proibido no Wordmark.** O nome da marca era um `<span>` com `aria-label`, proibido em elemento sem papel (ARIA 1.2). Removido; o nome já é texto visível.
3. **Testes de navegador e recursos da máquina.** O Chromium dos testes não conecta, ou os cliques estouram o tempo, quando a máquina está com pouca memória livre (medido: 877 MB de 12 GB), na primeira execução a frio, com lint ou outra suíte rodando ao mesmo tempo, ou com um `vite dev` encerrado à força deixando `node_modules/.vite/lock` para trás. Rodando sozinhas, com memória disponível e sem lock órfão, todas as suítes passam. Mitigações: tempo de conexão da Vitest em 120 s e limite por teste do Playwright em 60 s.

### Comandos executados

```
pnpm --filter web run check
pnpm --filter web run lint
pnpm --filter web exec vitest --run
pnpm --filter web run test:e2e
pnpm --filter web run build && pnpm --filter web run bundle:report
```

## 2026-12-21 — Etapa 2 (fundação técnica), ambiente local Windows

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| API — exposição de dados | Rota inexistente retorna problem+json sem detalhes internos | `cargo test` (`tests/http.rs`) | Passou |
| API — exposição de dados | Banco fora do ar retorna 503 genérico | `cargo test` | Passou |
| API — headers | `nosniff`, `no-referrer`, `DENY`, `no-store` e `x-request-id` presentes | `cargo test` | Passou |
| API — DoS | Corpo acima de 1 MiB rejeitado com 413 | `cargo test` | Passou |
| API — exposição | `/docs` e `/openapi.json` retornam 404 fora de desenvolvimento | `cargo test` | Passou |
| API — segredos | `Secret` não aparece em `Debug` | `cargo test` (unitário) | Passou |
| Banco — multi-tenancy | Sem contexto, `app_current_tenant()` é NULL | `cargo test` (`tests/migrations.rs`, banco efêmero) | Passou |
| Banco — multi-tenancy | Contexto vale só dentro da transação e volta a NULL após o commit na mesma conexão | `cargo test` | Passou |
| API — qualidade | Lints do Clippy com `-D warnings` | `cargo clippy` | Passou (0 avisos) |
| API — em execução | `/health/live` e `/health/ready` 200 com o banco real; 404 em problem+json; headers presentes | `curl` contra `127.0.0.1:8080` | Passou |
| BFF — SSRF | Caminhos `../`, `//host`, `http://host` e codificados mantêm o host da API | Vitest (`proxy.spec.ts`) | Passou |
| BFF — CSRF | POST sem Origin ou com Origin de outro site retorna 403 e não chega à API | Vitest | Passou |
| BFF — headers | `Authorization`, `Host`, `X-Forwarded-For` e `X-Request-Id` do cliente não são repassados; IP e id definidos pelo servidor | Vitest | Passou |
| BFF — exposição | `Server` e `Location` da API não vazam; vários `Set-Cookie` preservados | Vitest | Passou |
| BFF — exposição | API fora do ar gera 502 sem detalhes de rede; tempo limite gera 504 | Vitest | Passou |
| Web — tipos | Tipos e componentes sem erros | `svelte-check` | Passou (0 erros, 0 avisos) |
| Web — lint | Prettier e ESLint (regras com tipos) | `pnpm lint` | Passou |
| Contrato | `openapi.json` regenerado do código e tipos TS regenerados idênticos aos versionados | `cargo run -- openapi`, `pnpm api:types` | Passou |
| Web — headers | CSP com nonce, sem `unsafe-inline`, com `frame-ancestors 'none'`; `nosniff`, `DENY`, COOP, Permissions-Policy | `curl` contra o build de produção (2026-12-20) | Passou |
| Integração — BFF → API → banco | Build de produção do web + API local: página mostra "API: disponível"; `GET /api/health/ready` 200 com `x-request-id` | `curl` | Passou |
| Integração — CSRF | `POST /api/*` sem Origin e com Origin de outro site: 403 sem chegar à API; mesma origem: repassado | `curl` | Passou |
| Integração — CORS | `OPTIONS /api/*` retorna 405, sem headers `Access-Control-*` | `curl` | Passou |
| Integração — SSRF | `/api/http:%2F%2Fevil.example%2F` chega à própria API (404), nunca a outro host | `curl` | Passou |
| Configuração | Variáveis privadas validadas no build e na inicialização | `vite build` | Passou após correção (ver achado 1) |
| CI e Compose | YAML de workflows, Dependabot e Compose válido; âncora de hardening aplicada ao `migrate` | `js-yaml` | Passou |

### Achados

1. **Conflito de nome de variável de ambiente.** A variável `API_TIMEOUT_MS` já existia no ambiente (usada por outra ferramenta, com valor `900000`) e derrubou o build pela validação de `src/env.ts`. Corrigido renomeando para `BFF_API_TIMEOUT_MS`. Lição: variáveis do projeto usam prefixo específico.
2. **Falha intermitente em `format.spec.ts`** (formatação de moeda): falhou uma vez numa rodada com a CPU em 100%, sem a mensagem capturada; passou em 8 execuções seguintes, isoladas e completas. Fica em observação; se voltar a ocorrer, capturar a saída completa.

### Pendentes (configurados, ainda não executados)

| Item | Motivo |
|---|---|
| cargo-deny, cargo audit, pnpm audit, Gitleaks, Semgrep, Trivy, CodeQL | Rodam no GitHub Actions; repositório ainda não publicado |
| Containers não-root, read-only e sem capabilities | Docker ainda não instalado (ADR-0013) |
| OWASP ZAP | Exige ambiente de homologação (Etapa 7) |
