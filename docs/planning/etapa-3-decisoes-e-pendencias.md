# Etapa 3: decisões de execução e pendências menores

Decisões tomadas durante a implementação do [plano da Etapa 3](etapa-3-plano-de-implementacao.md), cada uma com o motivo e o custo se estiver errada. As decisões de arquitetura ficam em [docs/decisions/](../decisions/README.md).

## Preparação

- core.longpaths=true na config local do repo — manutenção do git falhava por caminho > 260 — custo se errado: nenhum (só local).
- títulos '### Tarefa N:' viraram '### Task N:' no plano — os scripts de execução só reconhecem 'Task' — custo se errado: nenhum (só rótulo).

## Tarefa 1

- aviso de peer 'runed@0.35.1 quer @sveltejs/kit ^2.21' aceito — peer opcional (peerDependenciesMeta), só usado por runed/kit use-search-params, que bits-ui não importa — custo se errado: um componente do bits-ui quebraria em runtime, os testes de componente pegariam.
- servidores E2E com 'node build' (adapter-node) em vez de 'vite preview' — Vite 8 recusa dois previews do mesmo projeto; node build é o servidor real de produção — custo se errado: nenhum aparente.
- home.e2e passou a checar CSP por diretiva (script-src/style-src sem unsafe-inline; style-src-attr = 'unsafe-inline') — a regra antiga proibia unsafe-inline no header inteiro, incompatível com a ADR-0016 aprovada — custo se errado: nenhum, a proibição relevante continua testada.
- style-src-attr 'unsafe-inline' aplicado (ADR-0016) — sonda mediu só violações de atributo (anunciador do SvelteKit, inputs ocultos do bits-ui); condição autorizada — custo se errado: atributo style injetado poderia alterar aparência (sem execução de código).

## Tarefa 3

- color.ts excluído da guarda no-raw-styles — é o conversor de cores e precisa citar oklch/#rgb nos comentários e no código — custo se errado: nenhum (não aplica estilo).
- raios como --radius-sm/md/lg (4/6/8px) direto no @theme (theme.css), classes rounded-sm/md/lg — nome '--radius' colidiria com o namespace do Tailwind; não depende de tema — custo se errado: nenhum.
- sombras como --elevation-popover/modal em tokens.css (contêm cor) mapeadas para --shadow-popover/modal no @theme — a guarda exige cor só em tokens.css — custo se errado: nenhum.
- easing usa o 'ease-out' padrão do Tailwind; tamanhos de ícone ficam no Icon (size-4/5/6) em vez de tokens --icon-* — evita duplicar escalas que o Tailwind já tem — custo se errado: baixo, um lugar só para mudar.
- --status-sent usa accent-600 (claro) em vez de accent-500 — a mesma cor serve ao rótulo, que precisa de 4,5:1 (accent-500 dá 3,68) — custo se errado: nenhum, só tom mais firme.
- guarda no-raw-styles ignora nomes precedidos de hífen ((?<![\w-])) — variáveis CSS como --text-muted davam falso positivo — custo se errado: classe colada a hífen escaparia (improvável).

## Tarefa 5

- @font-face próprio (src/lib/styles/fonts.css) com os arquivos latin e latin-ext do pacote, em vez de importar wght.css — o pacote não tem CSS por subconjunto; assim só 2 woff2 entram no build — custo se errado: atualizar unicode-range à mão se o pacote mudar.
- removido o <title> próprio da página inicial — o título padrão vem do layout via pageTitle(); a Tarefa 14 refaz a página — custo se errado: nenhum.

## Tarefa 6

- componentes escritos à mão no padrão shadcn-svelte (tailwind-variants + WithElementRef), sem components.json — a CLI 1.8.2 recusa o projeto porque exige aliases de caminho no tsconfig e o Kit 3 usa imports '#lib'; ela não alterou nada; o plano já previa restilizar tudo — custo se errado: atualizações do shadcn não chegam via CLI (seriam reescritas de qualquer forma).
- tipo WithElementRef exportado de #lib/utils/cn.js — o padrão shadcn o importa de utils; evita arquivo extra — custo se errado: nenhum.
- cn.spec confere que THEME_COLORS acompanha theme.css — sem isso, cor nova no tema faria o tailwind-merge confundir text-<cor> com text-<tamanho> — custo se errado: nenhum.
- exceção de lint svelte/no-navigation-without-resolve só no <a> do Button — componente genérico; quem chama passa o href resolvido — custo se errado: link sem base path num deploy com subcaminho.

## Tarefa 7

- Field entrega ao controle os atributos prontos ({ id, aria-describedby, aria-invalid, aria-required }) em vez de { id, describedBy, invalid } — espalhar direto no input evita mapeamento repetido em cada uso — custo se errado: a Etapa 4 adapta o Superforms a esses nomes.
- formatDecimal(amount) adicionado a format.ts e usado por formatMoneyInput — reaproveita a validação e o Intl de format.ts sem duplicar — custo se errado: nenhum.
- parseMoneyInput também recusa '1..234', ',5' e '12,' (casos extras testados) — mesma regra "sem adivinhação" do design — custo se errado: usuário redigita.
- teste do Field busca por papel e nome acessível (getByRole textbox name) — getByLabelText da Vitest inclui o asterisco aria-hidden; o nome acessível real é "Nome" — custo se errado: nenhum.
- componentes de teste (*.test.svelte) ao lado dos specs como harness — Field e MoneyInput precisam de snippet/bind, que render() não passa direto — custo se errado: nenhum (não entram no build: nada os importa fora dos testes).

## Tarefa 8

- Select.Root/Group/GroupHeading reexportados direto do bits-ui; só Trigger/Content/Item são restilizados — os outros não têm visual — custo se errado: nenhum.

## Tarefa 9

- animações de entrada (fade-in, pop-in, slide-in-left/right) como --animate-* com @keyframes no @theme, sem tw-animate-css — dependência fora da lista do plano; usam --duration-base, que vira 0ms com movimento reduzido; saída é instantânea — custo se errado: fechar sem animação (só estética).
- role="tooltip" posto no TooltipContent — bits-ui 2.24 liga aria-describedby mas não marca o conteúdo; o teste exigia o papel — custo se errado: papel duplicado se uma versão futura do bits-ui o adicionar (inofensivo).
- Sheet construído sobre o Dialog do bits-ui (como no shadcn-svelte), reaproveitando overlay, Title e Description do Dialog — mesmo comportamento de foco/Esc — custo se errado: nenhum.

## Tarefa 10

- Pagination com botões próprios + getPageItems, sem o Pagination do bits-ui — cada página tem nome "Página N" e aria-current; menos código para restilizar — custo se errado: nenhum.
- buttonVariants e badgeVariants movidos para variants.ts — o typescript-eslint não tipa exports do <script module> de um .svelte quando importados por outro componente — custo se errado: nenhum.
- StatusPill colore também o rótulo (text-status-*), além do ponto — os tokens de status já passam 4,5:1 na superfície e reforçam o estado — custo se errado: estética.
- Table.Head/Cell com prop numeric (text-right; Cell também tabular-nums) — torna a regra de valores numéricos do plano uma prop explícita — custo se errado: nenhum.

## Tarefa 11

- optimizeDeps.exclude ['phosphor-svelte'] no vite.config — causa raiz das recargas do Vite no meio dos testes (cada ícone novo reotimizava o pacote); reproduzido antes (1 recarga, 1 falha) e verificado depois (0 recargas com 2 ícones novos) — custo se errado: dev server carrega cada ícone usado como módulo separado (só os usados).
- Skeleton pulsa com motion-safe:animate-pulse em vez de usar --duration-base — um pulso de 180ms seria frenético; motion-safe já desliga com movimento reduzido — custo se errado: nenhum.
- cores do toast via variáveis do sonner (--normal-bg/text/border) numa regra fora de @layer com especificidade maior, sem atributo style e sem richColors — segue o tema pelos tokens; theme do sonner fica no padrão — custo se errado: o botão de fechar usa os cinzas do sonner no tema escuro escolhido manualmente.
- tipo IconComponent único (icon/types.ts) usado por Icon e EmptyState — evita tipos de ícone divergentes — custo se errado: nenhum.
- Alert com papel por variante numa tabela (variants.ts): só danger é role="alert" — teste de texto usa conteúdo completo (toHaveTextContent da Vitest não aceita trecho) — custo se errado: nenhum.

## Tarefa 12

- optimizeDeps.include ['layerchart'] — só aparece no import() do LazyLineChart; sem isso o Vite o otimizava no meio da rodada (47s aqui) e recarregava a página; o próprio Vite recomenda o include — custo se errado: nenhum.
- LazyLineChart ganhou estado de erro ("Não foi possível carregar o gráfico.") no {:catch} — sem ele, falha no import deixava a área vazia em silêncio — custo se errado: nenhum.
- gráfico com primitivos do LayerChart (Chart/Svg/Axis/Area/Spline) e legenda própria em <figcaption>, não o preset LineChart — controle das classes de cor dos tokens e da área só na série 1 — custo se errado: sem tooltip de ponto por enquanto (dados ficam na legenda e nos eixos).
- testes esperam até 20s pelo primeiro carregamento do gráfico — o import frio do LayerChart leva ~5s nesta máquina; o skeleton cobre esse tempo na tela — custo se errado: teste mais lento quando falhar.
- browser.connectTimeout 120s no projeto client da Vitest — a sessão do Chromium passou do padrão de 60s três vezes nesta máquina, sem falha de teste — custo se errado: falha real de conexão demora 2 min para aparecer.

## Tarefa 13

- item ativo = o de href mais específico que casa com a página (activeNavHref) — o plano dizia "igual ou começa com href/" e ao mesmo tempo exigia que /t/x não ficasse ativo em /t/x/clientes/123; só o mais específico satisfaz os dois — custo se errado: nenhum aparente.
- testes de navegador carregam o CSS real do app (src/test/setup-browser.ts importa layout.css) — sem isso, largura de tela, truncamento e visibilidade não eram testáveis; suíte inteira continuou verde (213/213) — custo se errado: testes de componente um pouco mais lentos.
- barra só com ícones via MediaQuery (svelte/reactivity) para ligar o Tooltip só entre 768 e 1023 px; rótulo fica sr-only nessa faixa, então o nome acessível do link continua sendo o rótulo — custo se errado: nenhum.
- teste do PageHeader verifica que a página não rola na horizontal e que o h1 termina dentro dos 375 px, em vez de scrollWidth <= clientWidth do próprio h1 — o h1 truncado sempre tem scrollWidth maior (é o texto escondido pelas reticências) — custo se errado: nenhum.
- ThemeSwitcher guarda os refs dos botões em $state — Svelte avisava binding_property_non_reactive — custo se errado: nenhum.
- sem {@const} (descontinuado no Svelte 5.62 em modo runes); expressões inline — custo se errado: nenhum.

## Tarefa 14

- guarda do catálogo num +layout.server.ts de /dev/ui (não +page.server.ts) — cobre também /dev/ui/shell, a página da área logada em tela cheia usada no teste de rolagem — custo se errado: nenhum.
- AppShell de exemplo em rota própria /dev/ui/shell — o AppShell ocupa a tela inteira (h-dvh); dentro do catálogo ele quebraria a página — custo se errado: nenhum.
- Wordmark sem aria-label — aria-label em <span> sem papel é proibido no ARIA 1.2 (axe aria-prohibited-attr); o nome já é texto visível. Testes do Wordmark passaram a procurar o texto — custo se errado: nenhum.
- página inicial mostra a marca no h1 ("Moxeva") e "Gestão comercial" logo abaixo; home.e2e confere o título da aba "Moxeva — Gestão comercial" e o h1 "Moxeva" — o plano pedia só o título; o h1 antigo ("Gestão comercial") deixou de existir — custo se errado: nenhum.
- estado da API na home virou um Badge "Disponível/Indisponível" sob o rótulo "Estado da API"; teste de unidade da home confere o texto do Badge — custo se errado: nenhum.
- AlertDescription sem opacity-90 — o axe (tema claro) mediu o texto verde a 90% abaixo de 4,5:1; os pares de cor dos alertas são medidos sem opacidade — custo se errado: nenhum (hierarquia fica no peso da fonte do título).
- teste de movimento reduzido aceita "0s" ou "0ms" — o minificador do CSS escreve 0ms como 0s; o valor é zero nos dois — custo se errado: nenhum.
- teste "escolher Escuro e recarregar" espera networkidle antes do clique — o seletor só responde depois da hidratação; numa rodada o clique chegou antes — custo se errado: quem clicar antes da hidratação num link lento não troca o tema até a página terminar de carregar (comportamento normal de SSR).
- timeout por teste do Playwright 60s — as falhas foram 'Test timeout of 30000ms exceeded while setting up "page"' (abrir o Chromium), em 2 de 5 rodadas; as verificações seguem com 5s — custo se errado: teste travado demora 1 min para falhar.

## Tarefa 15

- script do orçamento em TypeScript (scripts/report-bundle.ts, executado direto pelo Node 24) em vez de .mjs — o ESLint com regras de tipo recusava o JSON.parse sem tipo em JS; o TS tipa sem abrir exceção na regra; eslint.config.js inclui scripts/*.ts no projeto padrão — custo se errado: exige Node com remoção de tipos (22.18+/24), que o projeto já fixa.
- o relatório não conta o nó do layout padrão do SvelteKit usado por /dev/ui (pasta só com +layout.server.ts): 141 bytes gzip, medido — custo se errado: subestima /dev/ui em ~0,1 KB.
- correção do h1 da home (Wordmark sem tamanho grande: o text-base do Wordmark anula o text-3xl do h1) escrita e desfeita — os testes de navegador não conseguiram abrir o Chromium (RAM livre ~0,9 de 12 GB, timeouts sucessivos), então ela não pôde ser verificada — custo se errado: a marca na home continua pequena até a correção entrar.

## Correções da revisão final (2026-12-22)

- Campo de dinheiro: o valor acompanha cada tecla e só é formatado ao sair do campo; texto inválido bloqueia o envio nativo e, se o formulário ignorar isso, segue cru para a API recusar — custo se errado: o esquema da Etapa 4 precisa tratar esse texto como erro de campo.
- Paginação não aparece com lista vazia e trata página fora do intervalo como a mais próxima, sem alterar o valor de quem chama — custo se errado: a tela precisa voltar à página 1 quando um filtro encurta a lista.
- Título do menu é um `<div>` comum, sem o GroupHeading do bits-ui — custo se errado: o título não é anunciado como nome de um grupo.
- Abaixo de 640 px o seletor de tema fica no rodapé do menu; os dois seletores acompanham o `data-theme` do `<html>` — custo se errado: nenhum.
- A área da tabela só vira parada de teclado quando há o que rolar — custo se errado: nenhum.
- Linha selecionada não usa `aria-selected` (não vale em tabela comum); quem informa é a caixa de seleção da linha — custo se errado: uma linha selecionável sem caixa ficaria muda para o leitor de tela.
- A tabela só mostra a direção da ordenação; quem ordena é a página, a partir da API — custo se errado: nenhum.

## Pendências menores

Achados da revisão final que não bloqueiam a etapa.

- [ ] h1 da página inicial pequeno — dar ao Wordmark o tamanho lg (text-3xl) e usar <Wordmark size="lg" /> no h1, com o teste do tamanho.
- [ ] ThemeSwitcher mostra "Sistema" até hidratar (semear pelo cookie num +layout.server.ts).
- [ ] coletor de CSP do E2E não aguarda exposeFunction/addInitScript.
- [ ] overlay do Dialog clareia no tema escuro (criar token --overlay).
- [ ] Dialog e Sheet sem max-h/overflow em telas baixas.
- [ ] transition-colors sem duração explícita ignora movimento reduzido (apontar --default-transition-duration para --duration-fast).
- [ ] security-architecture diz que LayerChart e sonner precisam de style-src-attr; a ADR-0016 diz que não.
- [ ] guarda do /dev/ui só no load (proteger também em hooks.server.ts).
- [ ] botão "Abrir menu" sem aria-expanded/aria-controls; devolução de foco não testada ali.
- [ ] money aceita '00.123'; colagem com espaço não separável (saída do formatCurrency) sem teste.
- [ ] toasts usam o tema claro do sonner no tema escuro.
- [ ] onclick do link do Sidebar substitui o do Tooltip.Trigger (mesclar handlers).
- [ ] cores fora do sRGB recortadas no teste de contraste; success-text/success-bg claro com margem curta (4,72).
- [ ] pares de contraste sobre --surface-raised não estão na lista do teste.
