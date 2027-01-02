# Resultados de testes de segurança

Registro cronológico do que foi executado, onde e com qual resultado. Só entra aqui o que **de fato rodou**; o que está apenas configurado aparece como pendente.

## 2026-12-31 — Etapa 6, bloco 3 (administração do Moxeva e suspensão), ambiente Linux na nuvem

Máquina temporária com 4 processadores, PostgreSQL 18.7 instalado nela, Node 26.4.0 e Chromium. **Os tempos abaixo são da nuvem**, e não do computador de desenvolvimento. **A migration ainda não foi aplicada no banco de desenvolvimento:** é o passo 1 da Tarefa 8 do plano, feito com uma cópia de segurança antes.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Banco — alcance da administração | Todas as tabelas e colunas contra uma lista fechada; nome de cliente, valor, proposta, link, senha e IP recusados; grava só o plano, a suspensão, a própria sessão e a auditoria | `platform_schema.rs` | Passou |
| Banco — dona das tabelas | Participa da role `app_admin` e continua sem ver as empresas | `platform_schema.rs` | Passou |
| Acesso | Só o comando concede; toda rota responde 404 igual a um endereço inventado para quem não administra; método errado também | `platform_command.rs`, `platform_access.rs` | Passou |
| Sessão da administração | A comum não abre; vence em 30 minutos sem uso e em 8 horas; o cookie não serve a outra conta; some ao sair, trocar a senha ou perder o acesso; cinco senhas erradas | `platform_access.rs`, `platform.e2e.ts` | Passou |
| Registro | Sem auditoria, não entra, não abre empresa, não troca plano, não suspende nem reativa | `platform_access.rs`, `platform_tenants.rs`, `suspension.rs`, `platform_command.rs` | Passou |
| Suspensão | Toda rota que muda algo, lida do contrato, é recusada ao Dono; toda leitura continua; um pedido no meio do caminho não grava; links param e voltam; convite espera; sair da empresa funciona | `suspension.rs` | Passou |
| Quem está numa suspensa e noutra normal | Continua gravando na normal e cria uma empresa nova | `suspension.rs` (`quem_tambem_esta_numa_suspensa_segue_na_outra`), `platform.e2e.ts` | Passou |
| Proxy do navegador | Não chega à administração, com o endereço escrito de qualquer jeito, nem repassa o cookie dela | `proxy.spec.ts`, `platform.e2e.ts` | Passou |
| Ponta a ponta | Do comando à tela; suspender e reativar com administração, Dono, cliente e convidado de páginas abertas; tirar o acesso; só com o teclado; sem JavaScript; acessibilidade de 12 telas nos dois temas, a 375 px e no computador | Playwright, `tests/accounts` | Passou |
| Testes dos testes | 50 quebras de propósito, uma por vez | Scripts temporários | 50 percebidas, duas delas só pela ponta a ponta (abaixo) |
| `/admin` e um endereço inventado | 1.176 pedidos comparados, sem conta e com conta comum: 21 endereços, 7 métodos e 4 tipos de resposta. Inclui a barra no fim e os dados de uma página | Script temporário com `curl`; parte deles em `platform.e2e.ts` | Iguais, fora o que muda a cada pedido |
| Suítes | 654 testes da API, 1.565 do Vitest, 117 cenários com API e banco e 17 sem a API; Rustfmt, Clippy, `svelte-check`, Prettier e ESLint sem avisos. Rodadas depois das correções da revisão | `cargo test`, `vitest`, Playwright | Passou |

**O que foi quebrado de propósito, na API e no banco (28):** `current_user` numa regra; uma coluna a mais para a administração; o gatilho de uma tabela; a suspensão no ponto que confere a permissão, no link e ao sair; a tradução do erro do banco, no geral, no link e no convite; 401 no lugar do 404; os 30 minutos; as 8 horas; a sessão valendo com outra sessão comum; as duas cascatas; o registro da abertura; o motivo judicial na trilha e na tela da empresa; o nome de quem fez na linha da empresa; a API comum gravando `platform.*`; a recusa em produção; outra role na conexão; todos administrando; a senha sem limite; a trava com o Dono; a troca marcada; o cliente arquivado no uso; e a data ao suspender de novo.

**No site (14):** a recusa do proxy, de dois jeitos; o repasse de cookies; o cliente comum com o cookie da administração; `SameSite`; o carregamento antes do clique; a conferência no começo de uma ação; o texto do 404; o cache; os botões de membros; o formulário de configurações; a faixa; a mensagem de quem não pode; e o foco depois de suspender. **O texto do 404 e o foco só foram percebidos pela ponta a ponta.** O primeiro ganhou depois um teste rápido.

**Defeitos que a ponta a ponta achou, já corrigidos:**

1. **Dava para separar `/admin` de um endereço inventado:** o texto do erro, escrito dentro da página, era outro. As páginas ficaram idênticas, fora o que muda a cada pedido.
2. **Depois de suspender pelo teclado, o foco se perdia.** Agora vai para o título da empresa.

**O que a revisão independente achou de importante, já corrigido:** pedidos menos comuns ainda separavam `/admin` de um endereço inventado: a barra no fim (308), os dados de uma página (200) e os métodos que ela não aceita (405 e 204). Agora `reroute` (`src/hooks.ts`) decide antes de o SvelteKit escolher a página. O teste de ponta a ponta ganhou esses casos e foi visto falhar antes. As menores estão no [relatório](../planning/etapa-6-bloco-3-decisoes-e-pendencias.md#o-que-a-revisão-independente-achou). **Oito quebras novas, todas percebidas:** as duas partes de `reroute`; a pergunta interna atendida para quem vem de fora; as duas condições com a API fora do ar; o id no 404 do proxy; o texto do motivo; e a mudança do motivo na trilha da empresa.

**Um cenário do bloco 2 falhou uma vez na suíte inteira** (`plan.e2e.ts`, o limite de propostas). Era do teste, e não do produto: ele procurava um botão enquanto a janela com outro do mesmo nome ainda se fechava. Agora espera a janela fechar, e a suíte inteira passou de novo.

**Tempo de resposta da administração**, da API compilada para uso real, com mil empresas, 109.700 clientes, 139.800 propostas e 310.000 registros. 21 pedidos de cada, também com `plan_cache_mode = force_generic_plan`. A meta da lista é 100 ms:

| Pedido | Mediana, o maior dos dois modos | Pior |
|---|---:|---:|
| Lista, primeira página | 13 ms | 41 ms |
| Lista, última página | 19 ms | 22 ms |
| Busca por nome ou e-mail | 31 ms | 37 ms |
| Filtro por plano ou situação | 14 ms | 17 ms |
| Uma empresa, com o registro da abertura | 11 ms | 14 ms |
| Registros, primeira página e página 400 | 13 ms | 16 ms |

**O gatilho acrescenta 0,04 ms a cada gravação de uma empresa** (de 0,12 para 0,16 ms ao mudar um cliente, mediana de 5 rodadas de 5.000), igual nos dois modos.

**O que não foi testado:** a migration no banco de desenvolvimento; o Windows; um leitor de tela de verdade; e a recusa em produção pelo executável, que parou antes, por faltar outra configuração obrigatória (a recusa passou no teste do código de configuração).

## 2026-12-31 — Etapa 6, bloco 2 (planos e limites), ambiente Linux na nuvem

Máquina temporária com 4 processadores, PostgreSQL 18.7 instalado nela, Node 26.4.0 e Chromium. **Os tempos abaixo são da nuvem**, e não do computador de desenvolvimento. **A migration ainda não foi aplicada no banco de desenvolvimento:** é o único passo do plano que falta, e é feito com uma cópia de segurança antes.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Migration | Toda empresa antiga ganha o Grátis; sem enxergar as empresas, ou com uma de fora, para e desfaz tudo; desfazer e refazer | `subscriptions_schema.rs`, bancos descartáveis | Passou |
| Assinatura — banco | A API não escolhe o plano ao criar, não exclui, não muda o provedor nem os planos; uma empresa não alcança a de outra | `subscriptions_schema.rs`, `tenant_isolation.rs` | Passou |
| Limites — valor exato | O último cabe e o seguinte não, chamando a API direto, nos três limites | `plan_limits.rs` | Passou |
| Limites — concorrência | Dois pela última vaga, nos três limites; mais convites aceitos que vagas; plano trocado no meio de um cadastro | `plan_limits.rs` | Passou |
| Limites — o que não acrescenta | Acima do limite, ler, editar, arquivar, excluir, cancelar, responder e enviar a versão 2 continuam | `plan_limits.rs` | Passou |
| Troca de plano | Só o Dono; subir na hora, descer no dia 1º em São Paulo; dois Donos juntos; sem auditoria, nada troca | `subscription.rs`, `access.rs` | Passou |
| Exposição | Quem aceita um convite sem vaga não recebe o plano nem os números da empresa | `plan_limits.rs` | Passou |
| Ponta a ponta | Os três limites pela tela, com o aviso antes e sem perder o que foi digitado; descer e desistir; quem não é Dono; convite sem vaga; sem JavaScript; acessibilidade nos dois temas, a 375 px e no computador | Playwright, `tests/accounts` | Passou |
| Testes dos testes | 26 quebras de propósito, uma por vez, numa cópia do repositório | Script temporário | 26 percebidas, duas só depois de corrigir os testes (abaixo) |
| Suítes | 595 testes da API, 1.469 do Vitest, 109 cenários com API e banco e 17 sem a API; Rustfmt, Clippy, `svelte-check`, Prettier e ESLint sem avisos. Rodadas depois das correções da revisão | `cargo test`, `vitest`, Playwright | Passou |

**O que foi quebrado de propósito:** o `NO FORCE` e as conferências da migration; o gatilho; o RLS; a permissão de gravar em outras colunas (de dois jeitos); a trava, em cada limite, ao aceitar um convite e na troca de plano; a trava e o plano numa consulta só; `<` por `<=`, nos limites e na vaga; o fuso, no começo e no fim do mês; as versões da proposta (de dois jeitos); o convite vencido; o cliente arquivado; a conferência ao desarquivar; o teto de 10.000; a permissão da rota; o plano que vale hoje, na troca e nos limites; e o aviso de demonstração.

**Duas passaram despercebidas na primeira vez, e o código já estava certo nas duas.** Faltava testar a noite do último dia do mês, que em Londres já é o mês seguinte, e o limite novo valendo depois de uma descida. Os testes ganharam os dois casos. As duas quebras da permissão de gravar só foram tentadas depois de a revisão apontar que o teste antigo não as perceberia, e com ele já corrigido.

**Conferir um limite**, como `app_user`, com 9.900 clientes ativos e 19.995 propostas, 1.679 delas no mês. Mediana de 10 rodadas, planejar e executar, no maior dos dois modos (`plan_cache_mode` automático e `force_generic_plan`). A meta é 10 ms:

| Consulta | Mediana | Pior rodada |
|---|---:|---:|
| Travar a assinatura | 0,09 ms | 0,65 ms |
| Ler o plano | 0,18 ms | 1,43 ms |
| Contar pessoas e convites | 0,40 ms | 2,08 ms |
| Contar clientes ativos | 2,94 ms | 4,59 ms |
| Contar propostas do mês | 1,26 ms | 6,38 ms |
| Contar propostas, com as 19.995 no mesmo mês | 6,21 ms | 7,44 ms |

**A última linha levava 39 ms antes de um ajuste**, porque o começo do mês era calculado de novo a cada proposta. Agora é calculado uma vez, e o resultado é o mesmo. A tela do plano, que conta tudo, responde em 9 ms.

**Cadastros simultâneos na mesma empresa**, com a API compilada para uso real:

| | Sem a trava | Com a trava |
|---|---:|---:|
| Um cadastro sozinho | 8,6 ms | 10,8 ms |
| 20 de uma vez, até o último responder | 44 ms | 153 ms |
| 250 de uma vez, até o último responder | 0,4 s | 1,5 s |
| A consulta mais lenta de outra empresa durante os 250 | 0,2 s | 1,2 s |

**A trava tem um preço:** os cadastros de uma empresa andam um por vez. Uma pessoa não passa de 300 pedidos por minuto, e nenhuma consulta de outra empresa falhou. Várias pessoas ao mesmo tempo poderiam passar da espera máxima de 3 s, e isso está nos [riscos](threat-model.md). **E tem um ganho:** sem ela, 250 pedidos juntos puseram até 109 clientes nas 100 vagas que faltavam para o teto de 10.000. Com ela, entraram 100.

**O que não foi testado:** a migration no banco de desenvolvimento; o Windows; e um leitor de tela de verdade.

## 2026-12-30 — Etapa 6, bloco 1 (auditoria consultável), ambiente Linux na nuvem

Máquina temporária com 4 processadores, PostgreSQL 18.7 instalado nela, Node 26.4.0 e Chromium. **Os tempos abaixo são da nuvem**, e não do computador de desenvolvimento. **A migration ainda não foi aplicada no banco de desenvolvimento:** é o único passo do plano que falta, e é feito com uma cópia de segurança antes.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Migration | Copia o histórico de duas empresas sem mudar evento, ordem, hora, pessoa nem conteúdo; uma cópia errada desfaz tudo; desfazer devolve a leitura antiga | `budget_events.rs`, bancos descartáveis | Passou |
| Histórico — integridade | Não muda nem sai sozinho, nem direto no banco; sai com o orçamento; continua igual com a auditoria apagada; ou grava nos dois lugares, ou em nenhum | `budget_events.rs` | Passou |
| Auditoria — acesso | Vendas e Leitura, 403; quem não participa, 404; registro de outra empresa no filtro, a mesma resposta de um inventado | `audit.rs`, `access.rs`, `tests/accounts` | Passou |
| Auditoria — exposição | IP, navegador, identificador do pedido e de pessoa fora da resposta | `audit.rs` | Passou |
| Auditoria — consulta | Último ano, dias de São Paulo, páginas sem pular nem repetir com registros do mesmo instante, filtros combinados | `audit.rs` | Passou |
| Frases | As 40 ações, cada uma com todos os detalhes e com nenhum. Uma ação e um campo de mentira, postos no contrato, fizeram `pnpm run check` falhar | `audit.spec.ts`, `svelte-check` | Passou |
| Ponta a ponta | Do convite à frase na tela, filtros, pessoa que saiu, link para o cliente; quem não pode ver; só com o teclado; sem JavaScript; acessibilidade nos dois temas, a 375 px e no computador | Playwright, `tests/accounts` | Passou |
| Testes dos testes | 13 quebras de propósito, uma por vez, numa cópia do repositório | Script temporário | 12 percebidas. A outra é esperada (abaixo) |
| Suítes | 563 testes da API, 1.371 do Vitest, 101 cenários com API e banco e 17 sem a API; Rustfmt, Clippy, `svelte-check`, Prettier e ESLint sem avisos. Rodadas de novo depois das correções da revisão | `cargo test`, `vitest`, Playwright | Passou |

**O que foi quebrado de propósito:** o `NO FORCE` da migration; a conferência dela; o identificador copiado; a cascata (de dois jeitos); a gravação em `budget_events`; a permissão da rota; a empresa na busca do registro usado como filtro; o limite de 1 ano; o fuso; e o desempate por identificador. **Tirar só a empresa da consulta não derruba nenhum teste, porque o RLS ainda segura.** Sem os dois, o teste falha; e, sem o RLS, a consulta sozinha ainda protege a rota.

**Consultas da tela**, com 500 mil registros de uma empresa em quase um ano, como `app_user`. Cinco rodadas de cada, com o plano escolhido pelo banco e de novo com `plan_cache_mode = force_generic_plan`. A meta é 50 ms:

| Consulta | Mediana, o maior dos dois modos | Pior rodada |
|---|---:|---:|
| Sem filtro, primeira página e uma de 300 dias atrás | 0,15 ms | 0,43 ms |
| Cada um dos seis assuntos, primeira página e antiga | 0,17 ms | 0,28 ms |
| Pessoa com muitos registros, primeira página e antiga | 0,30 ms | 0,39 ms |
| Pessoa com poucos registros, primeira página e antiga | 0,15 ms | 0,21 ms |
| Pessoa, assunto e um dia | 0,05 ms | 0,07 ms |
| Lista de pessoas do filtro | 0,58 ms | 1,51 ms |
| Ler os 26 registros com nomes e números | 2,42 ms | 4,41 ms |

**A migration**, nesse banco: 6,0 s, com cerca de 325 mil eventos copiados e conferidos. **Gravar um registro na auditoria** passou de 0,022 ms para 0,026 ms, por causa dos índices.

**O que não foi testado:** a migration no banco de desenvolvimento; os scripts do Windows; e um leitor de tela de verdade.

## 2026-12-30 — Etapa 5, bloco 4 (PDF, logo e painel), conferência no Windows

O código que veio da nuvem (`3a0b4e4`), testado de novo no computador de desenvolvimento.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| API | 531 testes, com PostgreSQL de verdade | `cargo test --workspace` | Passou |
| API | Formatação e Clippy, sem avisos | `cargo fmt`, `cargo clippy` | Passou |
| Site | 1.296 testes; tipos, Prettier e ESLint sem avisos | Vitest, `svelte-check` | Passou |
| Contrato | OpenAPI e tipos do site gerados de novo, sem nenhuma diferença | `git status` | Passou |
| Segredos | Os 12 commits da ramificação | Gitleaks | Nenhum encontrado |

Os cenários de navegador (Playwright) não foram repetidos aqui: passaram na nuvem, e o disco deste computador está quase cheio.

**Depois da revisão independente**, com quatro correções no desenho do PDF: **535 testes da API**, formatação e Clippy passaram de novo. O site não mudou. Os quatro defeitos eram menores, e cada teste novo falhava antes ([lista](../planning/etapa-5-bloco-4-decisoes-e-pendencias.md#o-que-a-revisão-independente-achou)).

**O maior documento que a API aceita**, com 200 itens feitos quase só de quebras de linha, em desenvolvimento e antes das correções:

| Descrições | Tempo | Pico de memória do programa |
|---|---:|---:|
| Palavras comuns | 1,3 s | 77 MB |
| Uma letra por linha | 4,5 s | 185 MB |
| Só linhas em branco | 4,7 s | 153 MB |

Na versão final, que é cerca de duas vezes mais rápida (0,61 s contra 1,3 s no documento comum), a mesma proporção daria perto de 2,2 s. **É uma estimativa:** esse caso não foi medido nela. As correções deixaram o documento comum 0,1 s mais lento em desenvolvimento.

## 2026-12-30 — Etapa 5, bloco 4 (PDF, logo e painel), ambiente Linux na nuvem

Tarefas 6 a 9. Máquina temporária com 4 processadores e 15 GB, PostgreSQL 18.7 em contêiner e Chromium. **Os tempos abaixo são da nuvem**, e não do computador de desenvolvimento. O bloco só fecha com a Tarefa 10.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Painel — isolamento | Duas empresas com dados: nenhum número se mistura; quem não participa recebe 404 | `dashboard.rs` | Passou |
| Painel — definições | Os oito orçamentos do ensaio, vencida seguida de aprovada, taxa vazia, fuso de São Paulo e os pontos de cada período | `dashboard.rs` | Passou, com um teste novo (achado 3) |
| PDF e logo — links que não valem | A proposta vencida não entrega PDF nem logo, na API e no navegador | `proposal_link.rs`, `tests/accounts` | Passou |
| PDF — conexões | Quem espera a vez de gerar não segura conexão do banco, nas três rotas | `pdf.rs`, `proposal_link.rs` | Passou, com um teste novo (achado 2) |
| Demonstração | `api seed-demo` cria as seis situações, com "(demonstração)" em todo nome e título, e nenhum e-mail sai. Rodar de novo não muda nada | `seed_demo.rs` e o comando de verdade, na versão final | Passou |
| Ponta a ponta | PDF baixado pela empresa e pelo cliente sem sessão; PDF com mudanças por salvar; logo enviada, vista, trocada e removida; painel de uma empresa nova até a aprovação; tudo o que cabe também sem JavaScript; acessibilidade nos dois temas, a 375 px e no computador | Playwright, `tests/accounts` | Passou após correção (achado 1) |
| Testes dos testes | 17 quebras de propósito, uma por vez, numa cópia do repositório | Script temporário | 15 percebidas de primeira. As outras duas ganharam teste e agora também são (achados 2 e 3) |
| Suítes | 531 testes da API, 1.296 do Vitest, 96 cenários com API e banco e 17 sem a API; Rustfmt, Clippy, `svelte-check`, Prettier e ESLint sem avisos | `cargo test`, `vitest`, Playwright | Passou |

**O que foi quebrado de propósito:** a regra do banco que mostra a logo a quem tem o link (de três jeitos); a lista de formatos da imagem; o limite de dimensões; a vaga da fila presa à geração; a conexão devolvida antes de gerar (nas três rotas); o 404 da vencida; a escolha da última versão (de dois jeitos); o fuso (em três contas); e a auditoria do PDF (nas duas rotas da empresa).

**Gerar o PDF**, pedido inteiro, com descrições de 500 letras, na versão final:

| Itens | Mediana (20 rodadas) | Pior | Tamanho |
|---|---:|---:|---:|
| 1 | 14 ms | 20 ms | 34 KB |
| 20 | 39 ms | 43 ms | 67 KB |
| 200 | 268 ms | 312 ms | 377 KB |

**Dez pedidos ao mesmo tempo:** todos responderam 200. São gerados dois por vez, e o último esperou 0,27 s com 20 itens e 1,8 s com 200. Nesse meio-tempo, a lista de orçamentos respondeu em 10 a 31 ms.

**Memória da API:** 26 MB parada. Em 200 PDFs seguidos de 200 itens, dois por vez, foi a 168 MB nos primeiros 50 e parou em 170 MB (pico de 173 MB). Não cresce, mas também não volta logo ao que era.

**Painel** com 10 mil clientes, 20 mil orçamentos e 40.197 propostas numa empresa só. O tempo do banco soma todas as etapas do pedido, também a sessão e o vínculo com a empresa. A meta é 100 ms:

| Período | Banco, mediana (20 rodadas) | Banco, menor e pior | Pedido inteiro, mediana |
|---|---:|---:|---:|
| 30 dias | 77 ms | 71 e 111 ms | 85 ms |
| 90 dias | 79 ms | 76 e 89 ms | 86 ms |
| 12 meses | **101 ms** | 97 e 105 ms | 108 ms |

**Em 12 meses, a meta não foi cumprida, por 1 ms.** O ensaio do plano já tinha chegado a 105 ms. Quase todo o tempo é ler e ordenar as 40 mil propostas. Outra forma de achar a última versão foi testada e saiu mais lenta. O volume é muito maior que o de uma empresa pequena, e a diferença não se percebe na tela: ficou assim.

**JavaScript inicial (gzip)**

| Rota | Arquivos JS | JS inicial (gzip) | Etapa 5, bloco 3 |
|---|---:|---:|---:|
| `/` | 24 | 66,1 KB | 66,1 KB |
| `/entrar` | 40 | 95,5 KB | 95,5 KB |
| `/cadastro` | 40 | 95,0 KB | 95,0 KB |
| `/recuperar-senha` | 40 | 95,0 KB | 95,0 KB |
| `/convite` | 45 | 98,2 KB | 98,1 KB |
| `/conta` | 49 | 134,5 KB | 134,5 KB |
| `/conta/seguranca` | 55 | 145,3 KB | 145,3 KB |
| `/empresas` | 49 | 123,4 KB | 123,5 KB |
| `/empresas/nova` | 49 | 134,4 KB | 134,4 KB |
| `/t/[slug]` | 51 | 151,7 KB | 139,5 KB |
| `/t/[slug]/clientes` | 60 | 161,7 KB | 161,7 KB |
| `/t/[slug]/clientes/novo` | 67 | 171,3 KB | 171,3 KB |
| `/t/[slug]/clientes/[id]` | 72 | 180,9 KB | 180,8 KB |
| `/t/[slug]/clientes/[id]/editar` | 67 | 171,3 KB | 171,3 KB |
| `/t/[slug]/catalogo` | 59 | 161,3 KB | 161,3 KB |
| `/t/[slug]/catalogo/novo` | 67 | 171,3 KB | 171,3 KB |
| `/t/[slug]/catalogo/[id]` | 72 | 176,6 KB | 176,6 KB |
| `/t/[slug]/orcamentos` | 57 | 154,1 KB | 154,1 KB |
| `/t/[slug]/orcamentos/novo` | 67 | 182,3 KB | 182,2 KB |
| `/t/[slug]/orcamentos/[id]` | 77 | 192,3 KB | 192,1 KB |
| `/t/[slug]/propostas` | 56 | 153,3 KB | 153,3 KB |
| `/t/[slug]/propostas/[id]` | 75 | 183,5 KB | 182,9 KB |
| `/t/[slug]/membros` | 65 | 174,0 KB | 173,9 KB |
| `/t/[slug]/configuracoes` | 70 | 174,5 KB | 169,6 KB |
| `/p/[token]` | 35 | 78,8 KB | 78,5 KB |

A página do cliente, `/p/[token]`, continua abaixo de 100 KB. O gráfico fica fora desses números: só é carregado quando aparece na tela.

**Imagem Docker da API:** 113 MB em disco, como o Docker informa; 31 MB comprimida, que é o que se transfere. No bloco 3 eram 60 MB: quase toda a diferença é o gerador de PDF. O `api.Dockerfile` não precisou mudar, e foi construído com o certificado da rede da nuvem, que não vai para a imagem final. Dentro dela, sem usuário root, com o disco só para leitura e sem permissões extras, a API entrou na conta de demonstração e gerou dois PDFs.

### Achados

O primeiro era um defeito, corrigido com um teste que falhava antes. Os outros dois eram testes que faltavam: cada teste novo falha com a quebra e passa sem ela.

1. **Sem JavaScript, "Remover" apagava a logo sem perguntar**, embora a pergunta existisse para quem tem JavaScript. Agora a página pergunta nos dois casos.
2. **Faltava um teste para o PDF da proposta na empresa:** se ele passasse a segurar uma conexão do banco enquanto é gerado, ninguém perceberia. O código já estava certo.
3. **Faltava um teste para o começo do período nos orçamentos criados:** com o fuso errado, os da noite da véspera entrariam na conta. O código já estava certo.

### Ainda não executado

- `cargo-deny`, `cargo audit` e Semgrep depois dos ajustes de 2026-12-30. Na `main`, em `cbbe0a2`, já com as bibliotecas novas, passaram `pnpm audit`, Gitleaks e Trivy. Os três falharam: os dois primeiros pelo `quick-xml`, que vem com o Typst ([exceção](vulnerability-management.md#4-exceções-ativas)), e o Semgrep por um alarme falso no programa que mede o PDF. O resultado novo sai no próximo push.
- Os scripts do Windows e o envio real de e-mail.

## 2026-12-29 — Etapa 5, bloco 4 (PDF, logo e painel), ambiente local Windows

Só a medição do Typst (Tarefa 1); as outras estão na seção de cima. Feita no computador de desenvolvimento, que tem disco mecânico e 12 GB de memória.

**Decisão: o Typst fica.** Os dois limites da especificação foram respeitados:

| Medida | Limite | Resultado |
|---|---:|---:|
| Recompilar a API depois de uma mudança comum | até 30 s a mais | **13,7 s a mais** (de 20,9 para 34,6 s) |
| PDF de 200 itens na versão final | até 3 s | **0,61 s** |

**Recompilar**, em 7 rodadas de cada, sem contar a primeira:

| Situação | Mediana | Menor e maior |
|---|---:|---:|
| Sem o Typst | 20,9 s | 20,2 a 23,9 s |
| Com o Typst | 27,3 s | 25,8 a 28,4 s |
| Com o Typst otimizado em desenvolvimento (**como ficou**) | 34,6 s | 30,4 a 46,3 s |

Uma medição anterior, de 3 rodadas, foi descartada: com o Typst, deu 656, 60 e 28 s, números espalhados demais para decidir. A mediana dela, 60 s, passaria do limite. As 7 rodadas de cada situação foram feitas para tirar a dúvida.

**Gerar o PDF**, com descrições de cerca de 500 letras:

| Itens | Versão final (20 rodadas) | Desenvolvimento | Desenvolvimento, Typst otimizado |
|---|---:|---:|---:|
| 1 | 12 ms | — | — |
| 20 | 73 ms | — | 181 ms |
| 200 | 608 ms (pior: 776 ms) | 15,5 s | 1,3 s |

**O que mais mudou:**

- **Memória:** em 100 PDFs seguidos de 200 itens, o programa de medição não passou de 51 MB, sem crescer. A medida na API está na seção de cima.
- **Executável da API:** de 13,7 para 49,9 MB na versão final, e de 20,8 para 82,2 MB em desenvolvimento.
- **Primeira compilação:** a API sem o Typst leva 5 min 34 s em desenvolvimento. As bibliotecas novas somaram 44 min, com o resto já compilado. A versão final inteira levou 37 min. Só se repete quando a pasta de compilação é apagada ou uma versão muda.

**Bibliotecas:** entraram 202, e nenhuma versão que já existia mudou. As licenças declaradas de 200 estão na lista de `deny.toml`; as outras duas (`crunchy` e `fontconfig-parser`) não são usadas no Windows e não foram baixadas. O `cargo deny` rodou no GitHub em 2026-12-30: licenças, fontes e versões passaram, e o `quick-xml` virou exceção documentada.

## 2026-12-26 — Etapa 5, bloco 3 (propostas por link), ambiente Linux na nuvem

Rodado na mesma máquina temporária do bloco 2: 4 processadores, PostgreSQL 18.7 em contêiner e Chromium. Os tempos abaixo são dela, e não do computador de desenvolvimento.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Banco — isolamento | Uma empresa não lê, altera, apaga nem insere propostas ou eventos de outra | `tenant_isolation.rs` | Passou |
| Banco — contexto do link | Direto no banco, quem tem o link só lê a própria proposta, marca a visita e responde uma vez, no prazo; não alcança outra tabela | `proposals_schema.rs` | Passou |
| Banco — congelamento | O que foi enviado não muda nem se apaga, e uma situação final não volta atrás, até para a dona das tabelas | `proposals_schema.rs` | Passou |
| Banco — assinatura | A empresa não grava nome de cliente, visualização nem evento sem pessoa | `proposals_schema.rs` | Passou |
| API — autorização | Todas as rotas novas sem sessão (401), por quem não participa (404) e com cada uma das 4 funções; Leitura vê a proposta e não recebe o link | `access.rs`, `proposals.rs`, `proposal_changes.rs` | Passou |
| API — links que não valem | Trocado, cancelado, substituído, malformado e inventado têm a mesma resposta; o vencido diz que venceu e não entrega valores | `proposal_link.rs` | Passou |
| API — dados pessoais e segredos | CPF pela metade; motivo da recusa só para a equipe; e-mail de aviso sem texto do cliente; o link fora de logs, auditoria e eventos | `proposal_link.rs`, `proposals.rs`, `tests/logs.rs` | Passou |
| API — concorrência | Aprovar duas vezes, aprovar enquanto sai outra versão e aprovar enquanto o link é trocado têm um só resultado | `proposal_link.rs` | Passou |
| API — abuso | Até 10 respostas em 15 minutos por link, além do limite por endereço | `proposal_link.rs` | Passou |
| Propostas de ponta a ponta | Navegador, site compilado, API e banco reais: do orçamento ao aceite com o cliente sem sessão, recusa, versão nova com a antiga aberta, links que não valem, proposta vencida, prévia de mensagem, visita de alguém da empresa, conexão que cai, API fora do ar, orçamento mudado durante a conferência, cada função, só teclado, celular, sem JavaScript e acessibilidade nos dois temas | Playwright, `tests/accounts` | Passou após correção (achados 1 a 3) |
| Testes dos testes | 39 proteções quebradas de propósito, uma por vez: 14 no código da API, 19 no banco de testes e 6 no site. 36 foram percebidas. As outras três estão explicadas abaixo | Scripts temporários | Passou após correção (achado 4) |
| Suítes | 459 testes da API, 1.207 do Vitest (712 de servidor, 495 de componentes), 87 cenários com API e banco e 17 sem a API; Rustfmt, Clippy, `svelte-check`, Prettier e ESLint sem avisos | `cargo test`, `vitest`, Playwright | Passou |

**As três quebras que não foram percebidas.** Uma mostrou que faltava um teste, e ele foi escrito: a política do banco que impede responder de novo pelo link (achado 4). As outras duas não abrem nada, porque outra camada faz a mesma conferência. Tirar da API a condição "ainda está enviada" não muda o resultado, porque o banco confere de novo; tirando das duas, cinco testes falham. E trocar, nos eventos, "é este link" por "há algum link" não muda nada, porque quem tem um link só enxerga a própria proposta; tirar a conferência inteira é percebido, com um teste novo.

**Tempos com 200 itens**, todos com os textos no tamanho máximo, na API compilada para produção, em 10 rodadas:

| Pedido | Mediana | Máximo |
|---|---:|---:|
| Enviar (congela o documento e gera o link) | 20 ms | 28 ms |
| Abrir pelo link | 7 ms | 8 ms |
| Aprovar pelo link | 13 ms | 14 ms |
| Abrir na empresa | 12 ms | 16 ms |

**Tempos do banco com 20 mil orçamentos e 40 mil propostas** numa empresa só. A meta é 50 ms, e **as consultas em negrito passam dela** em pelo menos uma medição:

| Consulta | Orçamentos | Propostas |
|---|---:|---:|
| Primeira página | 2 a 6 ms | 2 a 3 ms |
| Última página | 20 a 23 ms | **89 a 97 ms** |
| Busca por texto | 2 a 3 ms | 2 a 3 ms |
| Busca por número | 14 a 16 ms | **47 a 69 ms** |
| De um cliente | 9 a 10 ms | — |
| Com filtro de situação | **41 a 59 ms** | 2 ms |
| Contagem, sem busca | **1 a 53 ms** | **31 a 59 ms** |
| Contagem com busca | não medida | **42 a 78 ms** |

O volume é muito maior que o de uma empresa pequena, e a diferença não se percebe na tela. Ficou assim; o motivo e a saída estão nas [decisões do bloco](../planning/etapa-5-bloco-3-decisoes-e-pendencias.md).

**JavaScript inicial (gzip)**

| Rota | Arquivos JS | JS inicial (gzip) | Etapa 5, bloco 2 |
|---|---:|---:|---:|
| `/` | 24 | 66,1 KB | 65,8 KB |
| `/entrar` | 40 | 95,5 KB | 95,1 KB |
| `/cadastro` | 40 | 95,0 KB | 94,5 KB |
| `/recuperar-senha` | 40 | 95,0 KB | 94,5 KB |
| `/convite` | 45 | 98,1 KB | 97,7 KB |
| `/conta` | 49 | 134,5 KB | 134,0 KB |
| `/conta/seguranca` | 55 | 145,3 KB | 144,2 KB |
| `/empresas` | 50 | 123,5 KB | 122,5 KB |
| `/empresas/nova` | 49 | 134,4 KB | 133,9 KB |
| `/t/[slug]` | 48 | 139,5 KB | 137,3 KB |
| `/t/[slug]/clientes` | 60 | 161,7 KB | 159,1 KB |
| `/t/[slug]/clientes/novo` | 67 | 171,3 KB | 168,4 KB |
| `/t/[slug]/clientes/[id]` | 72 | 180,8 KB | 177,2 KB |
| `/t/[slug]/clientes/[id]/editar` | 67 | 171,3 KB | 168,4 KB |
| `/t/[slug]/catalogo` | 59 | 161,3 KB | 158,9 KB |
| `/t/[slug]/catalogo/novo` | 67 | 171,3 KB | 168,9 KB |
| `/t/[slug]/catalogo/[id]` | 72 | 176,6 KB | 173,9 KB |
| `/t/[slug]/orcamentos` | 57 | 154,1 KB | 150,9 KB |
| `/t/[slug]/orcamentos/novo` | 67 | 182,2 KB | 179,0 KB |
| `/t/[slug]/orcamentos/[id]` | 77 | 192,1 KB | 185,4 KB |
| `/t/[slug]/propostas` | 56 | 153,3 KB | — |
| `/t/[slug]/propostas/[id]` | 74 | 182,9 KB | — |
| `/t/[slug]/membros` | 65 | 173,9 KB | 171,1 KB |
| `/t/[slug]/configuracoes` | 65 | 169,6 KB | 162,4 KB |
| `/p/[token]` | 35 | 78,5 KB | — |

A página do cliente, `/p/[token]`, tem 78,5 KB. As páginas públicas continuam abaixo de 100 KB, com pouca folga na do convite.

### Achados

Todos foram corrigidos, cada um com um teste que falhava antes. O 2 e o 3 vieram da revisão independente, que não encontrou problema crítico nem forma de alcançar dados de outra empresa.

1. **No celular, tocar em "Aprovar" parecia não fazer nada.** O formulário abria fora da tela, abaixo de um documento longo. Agora a página vai até ele.
2. **Se a API estivesse fora do ar na hora da resposta, o cliente perdia o nome e o motivo digitados**, e a página não dizia se a resposta tinha chegado. Agora o texto fica, e o aviso explica que tocar de novo é seguro.
3. **Sem JavaScript, um orçamento mudado durante a conferência saía sem aviso.** A confirmação levava as versões recém-carregadas, e não as que a pessoa tinha visto.
4. **Dois limites do banco não tinham teste próprio**: responder de novo pelo link e a empresa gravar uma visita sem pessoa. Os dois já funcionavam.

### Verificações de segurança do GitHub

No PR em rascunho, no commit `c7abfec`, passaram os três trabalhos do CI (API, site e contas de ponta a ponta), `cargo audit`, `pnpm audit`, Trivy e, depois dos ajustes abaixo, **`cargo-deny`, Gitleaks e Semgrep**. Só o CodeQL falha.

| Verificação | O que faltava | O que foi feito |
|---|---|---|
| `cargo-deny` | Uma licença fora da lista: a 0BSD, da `quoted_printable`, que a biblioteca de e-mail usa | Incluída em `deny.toml`. É permissiva, e não exige nem citar o autor |
| Gitleaks | Permissão para ler os commits do PR. Ele parava antes de procurar | `pull-requests: read`, só nesse trabalho. As três chaves de exemplo dos testes de `config.rs` estão em `.gitleaks.toml`, pelo valor exato: uma chave sorteada, posta num arquivo de teste, continua sendo apontada |
| Semgrep | 13 itens: 8 recomendações e 5 alarmes falsos | Tabela abaixo |

| Itens do Semgrep | Solução |
|---|---|
| 5 no Dependabot e 1 no pnpm: esperar antes de instalar uma versão recém-publicada | 7 dias nos dois. Atualizações de segurança do Dependabot não esperam |
| 2 no pnpm: recusar dependências de fontes incomuns e pacotes que perderam garantias de origem | Ligadas. Uma instalação limpa apontou `chokidar@4.0.3`: publicada à mão, em 2024, pelo mesmo autor das anteriores, e sem vulnerabilidade conhecida. É exceção só nessa versão |
| 2 em `main.rs` e 1 num teste de e-mail | Alarmes falsos, marcados no código com o motivo |
| 2 em testes do orçamento: expressão regular montada | Trocada por texto exato |

**CodeQL: em pausa** (decisão de 2026-12-30, mantida depois da publicação do repositório; ver `vulnerability-management.md`, seção 6). A análise termina, mas o GitHub recusa o resultado com "Code scanning is not enabled for this repository". A permissão que faltava (`actions: read`) entrou, e não era a causa principal. O repositório era privado na época, e a [licença do CodeQL](https://github.com/github/codeql-cli-binaries/blob/main/LICENSE.md) só permite análise automática de código aberto ou com a licença paga do GitHub. Tornar o repositório público não muda isso, porque a licença deste projeto é proprietária (ADR-0014). Enquanto ele não roda, **não se sabe se ele achou algo**; o Semgrep cobre parte do mesmo trabalho.

### Imagens de Docker

Construídas e usadas pela primeira vez, na nuvem, com `compose.yaml` e valores descartáveis. A construção usou uma cópia dos `Dockerfile` com o certificado da rede da nuvem, que não vai para a imagem final.

| Verificação | Resultado |
|---|---|
| `docker compose up` | **Falhava.** A imagem do PostgreSQL já cria o banco, e `01-roles.sql` parava ao tentar criá-lo de novo, sem dar o banco a `app_owner`. Corrigido: o script aceita o banco existente ou inexistente, e os dois casos ficam iguais |
| Espera pelo banco | O teste de saúde passou a usar TCP. Pelo socket, ele poderia responder durante a preparação, antes da hora |
| Uso de verdade | Entrar, orçamento de 200 itens com descrições de 500 letras, proposta, link e página do cliente: sem erro no navegador nem nos logs |
| Imagens | API com 60 MB e site com 346 MB; as duas sem usuário root, e o site com o disco só para leitura |

O modo de produção, com https e envio real de e-mail, fica para a Etapa 7.

### Ainda não executado

O envio real de e-mail e o teclado de um celular de verdade: ele foi imitado diminuindo a janela. Os scripts do Windows também não rodaram nesta rodada.

## 2026-12-26 — Etapa 5, bloco 2 (orçamentos), ambiente Linux na nuvem

Rodado numa máquina temporária na nuvem, com 4 processadores, PostgreSQL 18.7 em contêiner e Chromium. Os tempos abaixo são dessa máquina, e não do computador de desenvolvimento.

| Área | Teste | Ferramenta | Resultado |
|---|---|---|---|
| Banco — isolamento | Uma empresa não lê, altera, apaga nem insere orçamentos, itens ou contadores de outra | `tenant_isolation.rs` | Passou |
| Banco — regras próprias | Orçamento só aponta para cliente e item do catálogo da mesma empresa; o número não se repete; subtotal, desconto e total fecham | `budgets_schema.rs` | Passou |
| API — autorização | Todas as rotas novas sem sessão (401), por quem não participa (404) e com cada uma das 4 funções: Leitura vê e não muda nada | `access.rs`, `budgets.rs` | Passou |
| API — cálculo | Meio centavo sobe, o teto é conferido, e a prévia e o salvamento dão o mesmo resultado | `budget_preview.rs`, `budget_changes.rs`, testes unitários | Passou |
| API — concorrência | Dois orçamentos ao mesmo tempo têm números diferentes; com duas edições juntas, só uma vale; ninguém lê metade de um salvamento | `budgets.rs`, `budget_changes.rs` | Passou |
| API — exclusão | Cliente ou item do catálogo que está num orçamento não se exclui, nem com os dois pedidos ao mesmo tempo | `budget_changes.rs`, `customer_changes.rs`, `catalog.rs` | Passou |
| Site — o que foi digitado | A cópia guardada na aba só volta para a mesma pessoa e some ao sair da conta | Vitest, Playwright | Passou |
| Orçamentos de ponta a ponta | Navegador, site compilado, API e banco reais: montar, salvar, duplicar, recarregar no meio, sessão vencida, duas abas editando, cada função, só teclado, 200 itens e acessibilidade nos dois temas | Playwright, `tests/accounts` | Passou após correção (achado 1) |
| Testes dos testes | 43 proteções quebradas de propósito, uma por vez: 19 no código da API, 10 no banco de testes e 14 no site. Todas foram percebidas, e as rodadas de controle, sem quebra, passaram inteiras | Scripts temporários | Passou |
| Suítes | 350 testes da API, 980 do Vitest (609 de servidor, 371 de componentes), 65 cenários com API e banco e 17 sem a API; Rustfmt, Clippy, `svelte-check`, Prettier e ESLint sem avisos | `cargo test`, `vitest`, Playwright | Passou após correção (achados 1 e 2) |

**Tempos com 200 itens.** A prévia levou 4,6 ms na API compilada para produção (95% em até 5,6 ms, em três rodadas de 90 pedidos); a meta é 50 ms. Digitar na última linha levou 16 ms da tecla até a tela, com os maiores textos possíveis.

**JavaScript inicial (gzip)**

| Rota | Arquivos JS | JS inicial (gzip) | Etapa 5, bloco 1 |
|---|---:|---:|---:|
| `/` | 24 | 65,8 KB | 65,5 KB |
| `/entrar` | 39 | 95,1 KB | 93,9 KB |
| `/cadastro` | 39 | 94,5 KB | 93,4 KB |
| `/recuperar-senha` | 39 | 94,5 KB | 93,4 KB |
| `/convite` | 44 | 97,7 KB | 96,2 KB |
| `/conta` | 48 | 134,0 KB | 132,1 KB |
| `/conta/seguranca` | 54 | 144,2 KB | 142,3 KB |
| `/empresas` | 49 | 122,5 KB | 121,4 KB |
| `/empresas/nova` | 48 | 133,9 KB | 132,0 KB |
| `/t/[slug]` | 47 | 137,3 KB | 134,5 KB |
| `/t/[slug]/clientes` | 57 | 159,1 KB | 155,3 KB |
| `/t/[slug]/clientes/novo` | 63 | 168,4 KB | 164,6 KB |
| `/t/[slug]/clientes/[id]` | 68 | 177,2 KB | 168,2 KB |
| `/t/[slug]/clientes/[id]/editar` | 63 | 168,4 KB | 164,5 KB |
| `/t/[slug]/catalogo` | 57 | 158,9 KB | 155,0 KB |
| `/t/[slug]/catalogo/novo` | 65 | 168,9 KB | 165,1 KB |
| `/t/[slug]/catalogo/[id]` | 70 | 173,9 KB | 170,0 KB |
| `/t/[slug]/orcamentos` | 54 | 150,9 KB | — |
| `/t/[slug]/orcamentos/novo` | 61 | 179,0 KB | — |
| `/t/[slug]/orcamentos/[id]` | 68 | 185,4 KB | — |
| `/t/[slug]/membros` | 63 | 171,1 KB | 167,6 KB |
| `/t/[slug]/configuracoes` | 56 | 162,4 KB | 158,8 KB |

As páginas públicas continuam abaixo de 100 KB, com pouca folga na do convite.

### Achados

1. **Os totais do orçamento ficavam apagados demais para ler** (contraste de 3,3, quando o mínimo é 4,5) enquanto um número estivesse vazio ou errado, ou se a prévia falhasse. Agora mudam para a cor de texto secundário. O teste de acessibilidade só pegava isso por acaso; passou a conferir sempre.
2. **O ESLint acusava um erro em `ListFilters.svelte`**, no código que já estava na `main`. Corrigido, com o motivo escrito no arquivo.

### Verificações de segurança do GitHub

As ferramentas do CI passaram a rodar no GitHub. Na `main`, em `9ec2897`, `cargo audit`, `pnpm audit`, Trivy e Gitleaks passaram. O CI falhava pelos dois achados acima. **`cargo-deny`, Semgrep e CodeQL ainda falham** e não foram mexidos neste bloco:

- `cargo-deny` recusa licenças de bibliotecas que faltam na lista de permitidas.
- O Semgrep aponta 13 itens: espera mínima antes de atualizar bibliotecas (Dependabot e pnpm), leitura dos argumentos do comando em `main.rs`, pasta temporária num teste de e-mail e uma expressão regular montada num teste. Nenhum foi analisado a fundo.
- O CodeQL termina a análise e falha no fim, porque o fluxo não tem permissão para ler os dados da própria execução (`actions: read`).

### Ainda não executado

O envio real de e-mail. As imagens de Docker do projeto também não foram montadas nesta rodada.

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
