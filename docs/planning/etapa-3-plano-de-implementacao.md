# Etapa 3 — Design System do Moxeva: plano de implementação

**Objetivo:** criar os tokens, os temas, a tipografia, os componentes e o layout autenticado do Moxeva, com contraste e CSP verificados por testes.

**Arquitetura:** os valores visuais ficam num único arquivo de tokens CSS. Cada token traz os dois temas via `light-dark()`, e o tema ativo vem de um cookie lido no servidor. O Tailwind 4 expõe só os tokens semânticos como utilitários, com as cores padrão desligadas. Os componentes vêm do shadcn-svelte (bits-ui), copiados para o projeto e restilizados com esses utilitários.

**Stack:** SvelteKit 3.5, Svelte 5.62, Tailwind 4.3, shadcn-svelte 1.8.2 (CLI), bits-ui 2.24.3, tailwind-variants 4.1.0, clsx 2.1.1, tailwind-merge 3.7.3, @internationalized/date 3.12.4, phosphor-svelte 3.1.1, @fontsource-variable/inter 5.3.2, svelte-sonner 1.2.3, layerchart 2.17.0, @axe-core/playwright 4.14.1, Vitest 5 (projetos `client` em navegador e `server` em Node) e Playwright 1.66.

**Design:** [docs/specs/etapa-3-design-system.md](../specs/etapa-3-design-system.md). Leia-o antes de começar: os valores de cor, as tabelas de contraste e as decisões vêm de lá.

## Restrições globais

- Todos os comandos rodam de `apps/web`, exceto quando indicado. pnpm via `npx --yes pnpm@12.30.1` a partir da **raiz do repositório**, ou o `pnpm` global se já estiver instalado.
- Dependências novas com **versão exata** (sem `^`): as listadas em "Stack". Dependência fora da lista exige justificativa registrada no relatório da tarefa.
- Valores de cor (hex, `rgb(`, `hsl(`, `oklch(`) **só** em `src/lib/styles/tokens.css`. Exceção: arquivos SVG em `src/lib/assets/`.
- Nenhuma classe de cor padrão do Tailwind (`bg-blue-500`) nem nomes de token padrão do shadcn (`bg-primary`, `text-muted-foreground`). Os nomes permitidos estão na Tarefa 3.
- CSP: `script-src` e `style-src` nunca recebem `unsafe-inline` nem `unsafe-eval`. A única liberação possível é `style-src-attr 'unsafe-inline'`, condicionada à Tarefa 1.
- Variante `dark:` do Tailwind proibida em componentes. O tema escuro é resolvido nos tokens.
- Ícones: só `phosphor-svelte`, por meio do wrapper `Icon`, com peso `regular` (e `fill` só no item ativo da navegação). Sem emojis.
- Textos da interface em português, em sentence case. Identificadores de código em inglês.
- Dados de exemplo no catálogo sempre com o rótulo visível "Exemplo".
- Contraste mínimo: 4,5:1 para texto e 3:1 para elementos gráficos, nos dois temas.
- Commits: cada tarefa termina com um commit.

## Mudança em relação ao design

- **Catálogo `/dev/ui`:** ligado em `pnpm dev` ou com `UI_CATALOG=enabled`, já registrado no design (seção 7). Motivo: em modo de desenvolvimento, o SvelteKit acrescenta `'unsafe-inline'` a `style-src` por causa do Vite, então só o build de produção testa a CSP real.
- **`light-dark()` em vez de blocos separados:** o design (seção 6) descrevia blocos `:root`, `[data-theme="dark"]` e `@media`. O plano usa `light-dark()` com `color-scheme`, que dá o mesmo comportamento sem repetir cada token três vezes. É suportado por todos os navegadores atuais e, para alvos antigos, o Tailwind 4 (Lightning CSS) gera o fallback.

## Foco da revisão

Cinco situações que o design implica e que um teste precisa fixar (cada uma tem teste na tarefa indicada):

1. **Valor de dinheiro colado em formato diferente** (`R$ 1.234,56`, `1234.56`, `1.234`): aceita o prefixo "R$" e espaços. Ponto é sempre separador de milhar e vírgula sempre decimal; um formato ambíguo é rejeitado, nunca reinterpretado. Tarefa 7.
2. **Cookie de tema adulterado** (`"><script>`, `DARK`, vazio): vira `system`, e só um valor da lista permitida chega ao atributo HTML. Tarefa 4.
3. **Teclado e Escape em camadas flutuantes:** Dialog e Sheet fecham com Esc e devolvem o foco ao botão que os abriu. Tarefa 9.
4. **Texto longo** (nome de empresa ou título de página com 200 caracteres): é cortado com reticências e não estoura o layout em 375 px. Tarefa 13.
5. **Movimento reduzido:** com `prefers-reduced-motion: reduce`, as durações dos tokens viram `0ms`. Tarefa 3 (token) e Tarefa 14 (E2E).

---

### Tarefa 1: Chromium, sondagem da CSP e correção do `app.html`

**Arquivos:**
- Modificar: `src/app.html`, `package.json` (deps e script `test:e2e`), `playwright.config.ts`, `.github/workflows/ci.yml` (job `web`)
- Criar (temporário, apagado no fim da tarefa): `src/routes/dev/csp-probe/+page.svelte`
- Criar: `tests/e2e/csp.e2e.ts`, `tests/e2e/helpers/csp.ts`, `src/lib/server/catalog.ts`, `src/lib/server/catalog.spec.ts`
- Modificar: `src/env.ts` (variável `UI_CATALOG`)
- Condicional: `vite.config.ts`, `docs/decisions/0016-csp-style-src-attr.md`, `docs/decisions/README.md`

**Interfaces:**
- Produz: `collectCspViolations(page: Page): () => string[]` em `tests/e2e/helpers/csp.ts`. Ela registra as mensagens de console que contêm `Content Security Policy` e o evento `securitypolicyviolation`, e devolve uma função que lista o que foi coletado. As tarefas 13 e 14 reutilizam.
- Produz: variável `UI_CATALOG` em `env.ts` (opcional; qualquer valor diferente de `'enabled'` vale como desligado) e `isCatalogEnabled(isDev: boolean, value: string | undefined): boolean` em `src/lib/server/catalog.ts` (verdadeiro se `isDev` ou `value === 'enabled'`). Teste: `(false, undefined)`, `(false, 'ENABLED')` e `(false, '1')` resultam em `false`; `(true, undefined)` e `(false, 'enabled')` resultam em `true`.
- Produz: a configuração do Playwright com **dois servidores** sobre o mesmo build, `catalog` na porta 4173 (com `UI_CATALOG=enabled`) e `prod` na porta 4174 (sem a variável), usando a opção `env` do `webServer` (funciona no Windows). O build sai do `webServer` e entra no script: `"test:e2e": "playwright install chromium && vite build && playwright test"`. O `ci.yml` roda `pnpm run build` antes de `playwright test`.

- [ ] **Passo 1:** baixar o Chromium (autorizado): `pnpm exec playwright install chromium`. Esperado: termina sem erro. Em seguida, `pnpm exec vitest --run` deve passar nos dois projetos (`client` e `server`), incluindo `page.svelte.spec.ts`, que nunca tinha rodado.
- [ ] **Passo 2:** instalar as dependências com versão exata: `bits-ui@2.24.3 @internationalized/date@3.12.4 svelte-sonner@1.2.3 layerchart@2.17.0` (dependencies) e `@axe-core/playwright@4.14.1` (devDependencies).
- [ ] **Passo 3:** escrever o teste `tests/e2e/csp.e2e.ts`: `test('página inicial sem violação de CSP')` abre `/` no servidor `prod` e espera `violations()` igual a `[]`; `test('sonda: bibliotecas sem violação de CSP')` abre `/dev/csp-probe` no servidor `catalog` e espera o mesmo.
- [ ] **Passo 4:** criar a sonda `src/routes/dev/csp-probe/+page.svelte`, que renderiza:
  - um `Select.Root` do bits-ui com `name="sonda"`;
  - um `Checkbox.Root` com `name`;
  - `<Toaster />` do svelte-sonner, chamando `toast('sonda')` em `onMount`;
  - um gráfico de linha do LayerChart com 3 pontos e tooltip.

  O `+page.server.ts` da sonda lança `error(404)` quando `isCatalogEnabled(dev, UI_CATALOG)` é falso.
- [ ] **Passo 5:** trocar `<div style="display: contents">` do `app.html` por `<div class="contents">`.
- [ ] **Passo 6:** rodar `pnpm run test:e2e`. Registrar no relatório da tarefa cada violação encontrada, com biblioteca e diretiva.
- [ ] **Passo 7 (condicional):** se houver violação **só** de atributos de estilo, acrescentar `'style-src-attr': ['unsafe-inline']` em `vite.config.ts`, escrever a ADR-0016 (contexto: bibliotecas e componentes que exigiram; decisão: só `style-src-attr`; consequências: `script-src` e `style-src` intactos) e atualizar o índice. Se houver violação de outra diretiva, **parar e reavaliar** antes de seguir. Se não houver nenhuma, nada muda.
- [ ] **Passo 8:** apagar `src/routes/dev/csp-probe/` e o teste da sonda. Rodar `pnpm run test:e2e`: esperado PASS.
- [ ] **Passo 9:** commit `feat(web): Chromium local, testes de CSP e decisão sobre style-src-attr`.

### Tarefa 2: Matemática de cor e contraste

**Arquivos:**
- Criar: `src/lib/styles/color.ts`, `src/lib/styles/color.spec.ts`

**Interfaces:**
- Produz: `type Rgb = { r: number; g: number; b: number }` (sRGB com gama, de 0 a 1); `parseColor(value: string): Rgb`, que aceita `#rrggbb`, `#rgb` e `oklch(L% C H)` e lança `Error` para qualquer outro formato; `contrastRatio(a: Rgb, b: Rgb): number` (WCAG 2.x).

- [ ] **Passo 1:** escrever os testes. Usam `toBeCloseTo(x, 2)`, exceto quando indicado:
  - `contrastRatio(parseColor('#FFFFFF'), parseColor('#2F6BC4'))` ≈ 5.22
  - `contrastRatio(parseColor('#60A5FA'), parseColor('#FFFFFF'))` ≈ 2.54
  - `contrastRatio(parseColor('#1C1917'), parseColor('#FFFFFF'))` ≈ 17.49
  - `parseColor('oklch(71.4% 0.143 254.6)')` fica a no máximo 1/255 de `parseColor('#60A5FA')` em cada canal
  - `parseColor('oklch(53.6% 0.152 258.4)')` fica a no máximo 1/255 de `#2F6BC4`
  - `parseColor('red')` e `parseColor('rgb(0 0 0)')` lançam erro
- [ ] **Passo 2:** rodar `pnpm exec vitest --run --project server src/lib/styles/color.spec.ts`. Esperado: FAIL (módulo inexistente).
- [ ] **Passo 3:** implementar. Conversão OKLCH → OKLab → LMS → sRGB linear → sRGB com gama, com as matrizes de Björn Ottosson e valores fora da faixa cortados para 0–1. Contraste pela luminância relativa do WCAG 2.x.
- [ ] **Passo 4:** rodar de novo. Esperado: PASS.
- [ ] **Passo 5:** commit `feat(web): conversão OKLCH e cálculo de contraste`.

### Tarefa 3: Tokens, tema do Tailwind e testes de guarda

**Arquivos:**
- Criar: `src/lib/styles/tokens.css`, `src/lib/styles/theme.css`, `src/lib/styles/tokens-parser.ts`, `src/lib/styles/token-pairs.ts`, `src/lib/styles/tokens.spec.ts`, `src/lib/styles/no-raw-styles.spec.ts`
- Modificar: `src/routes/layout.css`, `src/routes/+page.svelte` (trocar `text-neutral-600` por `text-fg-muted`)

**Interfaces:**
- Consome: `parseColor` e `contrastRatio` (Tarefa 2).
- Produz os tokens CSS (todos em `:root`, cada cor como `light-dark(claro, escuro)` quando os temas diferem):
  - primitivos: `--stone-50…950` e `--accent-50, 100, 200, 300, 400, 500, 600, 700, 800, 950` (valores OKLCH da seção 4.2 do design), mais `--green-*`, `--red-*`, `--amber-*` e `--violet-*` só com os passos usados;
  - semânticos (nomes do design): `--bg`, `--surface`, `--surface-raised`, `--border`, `--border-input`, `--text`, `--text-muted`, `--text-subtle`, `--action`, `--on-action`, `--action-hover`, `--link`, `--selected-bg`, `--selected-fg`, `--selected-marker`, `--focus-ring`, `--danger`, `--on-danger`, `--danger-bg`, `--danger-text`, `--success-bg`, `--success-text`, `--warning-bg`, `--warning-text`, `--info-bg`, `--info-text`, `--status-{draft,sent,viewed,approved,rejected,expired}` e `--chart-1…4`;
  - escalas: `--radius-sm` 4px, `--radius` 6px, `--radius-lg` 8px; `--shadow-popover`, `--shadow-modal`; `--duration-fast` 120ms, `--duration-base` 180ms, `--ease-out`; `--icon-sm` 16px, `--icon-md` 20px, `--icon-lg` 24px.
- Produz os utilitários Tailwind de `theme.css` (`@theme inline`, com `--color-*: initial` antes). Estes são os **únicos** nomes de cor que componentes podem usar:
  - fundos e superfícies: `bg`, `surface`, `surface-raised`;
  - bordas: `line` (= `--border`), `line-input`;
  - texto: `fg`, `fg-muted`, `fg-subtle`;
  - ação, links e seleção: `action`, `on-action`, `action-hover`, `link`, `selected`, `on-selected`, `selected-marker`;
  - foco: `focus`;
  - erro: `danger`, `on-danger`, `danger-bg`, `danger-fg`;
  - sucesso, aviso e informação: `success-bg`, `success-fg`, `warning-bg`, `warning-fg`, `info-bg`, `info-fg`;
  - status e gráficos: `status-draft…expired`, `chart-1…4`.

  O mesmo arquivo define fonte, raios, sombras e durações. Exemplos de classe: `bg-surface`, `text-fg-muted`, `border-line-input`, `ring-focus`.
- Produz: `readTokens(css: string): Map<string, string>` e `resolveToken(tokens: Map<string, string>, name: string, scheme: 'light' | 'dark'): string`, que segue `var()` de forma recursiva, escolhe o ramo de `light-dark()` e lança erro em ciclo ou token inexistente.
- Produz: `TOKEN_PAIRS: readonly { fg: string; bg: string; min: 3 | 4.5; label: string }[]`, com todas as linhas da tabela 4.4 do design mais os pares de `danger`, `success`, `warning`, `info`, status (rótulo 4,5 sobre `--surface`; ponto 3 sobre `--surface`) e `chart-1…4` (3 sobre `--surface`).

- [ ] **Passo 1:** escrever `tokens.spec.ts`:
  - `readTokens` e `resolveToken` com um CSS mínimo inline (cadeia de `var()`, `light-dark()`, ciclo que lança erro);
  - `it.each(TOKEN_PAIRS × ['light','dark'])`, que lê `tokens.css` com `fs.readFileSync`, resolve `fg` e `bg` e espera `contrastRatio ≥ min`;
  - `--duration-fast` e `--duration-base` iguais a `0ms` dentro de `@media (prefers-reduced-motion: reduce)` (verificado no texto do CSS).
- [ ] **Passo 2:** escrever `no-raw-styles.spec.ts`. Ele percorre `src/**/*.{svelte,ts,css}`, exceto `src/lib/styles/tokens.css`, `src/lib/assets/**`, `*.spec.ts` e `src/lib/api/schema.d.ts`, e falha listando arquivo e linha para:
  - `/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(|oklch\(/i` (cor literal);
  - `/\b(?:bg|text|border|ring|fill|stroke|outline|divide|from|to|via|shadow|decoration|caret|accent)-(?:slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-\d{2,3}\b/` (paleta do Tailwind);
  - `/\b(?:bg|text|border|ring)-(?:primary|secondary|destructive|muted|muted-foreground|accent|accent-foreground|popover|popover-foreground|card|card-foreground|background|foreground|input|ring)\b/` (tokens padrão do shadcn);
  - `/\bdark:/` (variante proibida).
- [ ] **Passo 3:** rodar `pnpm exec vitest --run --project server src/lib/styles`. Esperado: FAIL (`tokens.css` inexistente; `+page.svelte` ainda usa `text-neutral-600`).
- [ ] **Passo 4:** escrever `tokens.css` e `theme.css`. `layout.css` passa a ter só `@import 'tailwindcss'` e os dois arquivos, mais a camada base:
  - `html { color-scheme: light dark }`, `[data-theme='light'] { color-scheme: light }`, `[data-theme='dark'] { color-scheme: dark }`;
  - `body` com `bg-bg text-fg`, fonte e `font-feature-settings: "cv11", "ss01"`;
  - `:focus-visible` com anel `--focus-ring` de 2 px e afastamento de 2 px.

  Os tons de status e de gráfico são escolhidos aqui, até o teste passar. Trocar a classe da página inicial.
- [ ] **Passo 5:** rodar os testes de `src/lib/styles`, `pnpm run check` e `pnpm run build`. Esperado: tudo PASS e build sem aviso do Tailwind.
- [ ] **Passo 6:** commit `feat(web): tokens de design, tema do Tailwind e testes de contraste`.

### Tarefa 4: Tema por cookie, sem piscar

**Arquivos:**
- Criar: `src/lib/theme/theme.ts`, `src/lib/theme/theme.spec.ts`, `src/lib/components/theme/ThemeSwitcher.svelte`, `src/lib/components/theme/ThemeSwitcher.svelte.spec.ts`
- Modificar: `src/app.html` (`<html lang="pt-BR" data-theme="%moxeva.theme%">`), `src/hooks.server.ts`

**Interfaces:**
- Produz, em `theme.ts`:
  - `THEMES = ['light', 'dark', 'system'] as const` e `type Theme`;
  - `THEME_COOKIE = 'moxeva-theme'`;
  - `parseTheme(value: string | null | undefined): Theme`;
  - `themeCookie(theme: Theme, secure: boolean): string` (`moxeva-theme=<v>; Path=/; Max-Age=31536000; SameSite=Lax`, mais `; Secure` quando `secure`);
  - `applyThemePlaceholder(html: string, cookieValue: string | undefined): string`.
- Produz: `ThemeSwitcher.svelte` (sem props), um grupo de três botões de opção, "Claro", "Escuro" e "Sistema", com `role="radiogroup"` e `aria-label="Tema"`. Ao escolher, ele define `document.documentElement.dataset.theme` e `document.cookie`. A Tarefa 13 o coloca no cabeçalho.

- [ ] **Passo 1:** escrever os testes de `theme.spec.ts`:
  - `parseTheme('dark') === 'dark'`;
  - `parseTheme('DARK')`, `parseTheme('"><script>')`, `parseTheme('')` e `parseTheme(undefined)` resultam em `'system'`;
  - `themeCookie('dark', true)` contém `; Secure`, e `themeCookie('dark', false)` não contém;
  - `applyThemePlaceholder('<html data-theme="%moxeva.theme%">', '"><x>')` resulta em `'<html data-theme="system">'`.
- [ ] **Passo 2:** escrever `ThemeSwitcher.svelte.spec.ts`:
  - clicar em "Escuro" leva `document.documentElement.dataset.theme` a `'dark'`, faz `document.cookie` conter `moxeva-theme=dark` e deixa o botão com `aria-checked="true"`;
  - as setas do teclado movem a seleção.
- [ ] **Passo 3:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 4:** implementar `theme.ts` e o componente. Em `hooks.server.ts`, passar a `resolve(event, { transformPageChunk })` a função `applyThemePlaceholder` com `event.cookies.get(THEME_COOKIE)`, mantendo os headers de segurança.
- [ ] **Passo 5:** rodar os testes. Esperado: PASS.
- [ ] **Passo 6:** commit `feat(web): tema claro, escuro e do sistema por cookie, sem script inline`.

### Tarefa 5: Tipografia e marca

**Arquivos:**
- Criar: `src/lib/components/brand/Wordmark.svelte`, `src/lib/components/brand/Wordmark.svelte.spec.ts`, `src/lib/config/brand.ts`
- Modificar: `src/lib/assets/favicon.svg`, `src/routes/+layout.svelte`, `src/hooks.server.ts` (opção `preload`), `src/lib/styles/theme.css` (`--font-sans`), `package.json`

**Interfaces:**
- Produz, em `brand.ts`: `BRAND = { name: 'Moxeva', tagline: 'Gestão comercial' } as const` e `pageTitle(title?: string): string`. A função devolve `'Moxeva — Gestão comercial'` sem argumento e `'Clientes — Moxeva'` com `'Clientes'`.
- Produz: `Wordmark.svelte` com a prop `size?: 'sm' | 'md'` (padrão `'md'`). Renderiza "Moxeva" em Inter 600 com `tracking-tight`, envolto num elemento com `aria-label="Moxeva"`.

- [ ] **Passo 1:** testes: `pageTitle()` e `pageTitle('Clientes')` com os valores exatos acima; o Wordmark renderiza o texto "Moxeva".
- [ ] **Passo 2:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 3:** instalar `@fontsource-variable/inter@5.3.2`.
  - Importar no `+layout.svelte` só os arquivos de subconjunto `latin` e `latin-ext`, se o pacote os oferecer. Senão, importar o CSS de peso variável: o `unicode-range` faz o navegador baixar só o necessário. Registrar no relatório qual foi o caso.
  - `--font-sans: 'Inter Variable', ui-sans-serif, system-ui, sans-serif`.
  - Em `hooks.server.ts`, `preload: ({ type, path }) => type === 'font' && path.includes('latin-wght-normal')`.
  - Favicon: monograma "M" branco num quadrado `#2F6BC4` com raio 3 numa caixa 16×16.
  - `<title>` padrão via `pageTitle()`.
- [ ] **Passo 4:** rodar os testes, `pnpm run build` e conferir que o HTML gerado de `/` contém `<link rel="preload"` com `as="font"`. Esperado: PASS.
- [ ] **Passo 5:** commit `feat(web): fonte Inter, marca Moxeva e favicon`.

### Tarefa 6: Utilitário `cn`, ícones, shadcn-svelte e botão

**Arquivos:**
- Criar: `components.json` (em `apps/web`), `src/lib/utils/cn.ts`, `src/lib/utils/cn.spec.ts`, `src/lib/components/ui/icon/Icon.svelte`, `src/lib/components/ui/icon/index.ts`, `src/lib/components/ui/button/*` (gerado e depois restilizado), `src/lib/components/ui/button/button.svelte.spec.ts`
- Modificar: `package.json`

**Interfaces:**
- Produz: `cn(...inputs: ClassValue[]): string` (clsx + tailwind-merge), configurado para reconhecer os nomes de cor da Tarefa 3. Exemplo: `cn('bg-surface', 'bg-action')` resulta em `'bg-action'`.
- Produz: `Icon.svelte` com as props `icon: Component` (um ícone do phosphor-svelte), `size?: 'sm' | 'md' | 'lg'` (16, 20 e 24; padrão `'md'`), `weight?: 'regular' | 'fill'` (padrão `'regular'`), `label?: string` (com label: `role="img"` e `aria-label`; sem label: `aria-hidden="true"`) e `class?: string`.
- Produz: `Button` com as props:
  - `variant: 'primary' | 'secondary' | 'ghost' | 'danger'` (padrão `'secondary'`);
  - `size: 'sm' | 'md' | 'icon'` (padrão `'md'`);
  - `loading?: boolean`, que desabilita o clique, mostra um spinner e define `aria-busy="true"`;
  - `href?: string` (vira `<a>`) e os atributos HTML nativos.

  Cores das variantes: `primary` usa `bg-action text-on-action hover:bg-action-hover`; `secondary` usa `bg-surface border border-line-input text-fg`; `ghost` usa `text-fg hover:bg-selected`; `danger` usa `bg-danger text-on-danger`. Raio `--radius`, altura 32 px (`sm`) e 36 px (`md`).
- Produz: `components.json` com os aliases do projeto. `#lib/components/ui`, `#lib/utils/cn.js` e `#lib/hooks` substituem `$lib`. Os imports gerados terminam em `.js` ou `.svelte`. Se a CLI recusar `#lib`, gerar com `$lib` e trocar à mão.

- [ ] **Passo 1:** testes:
  - `cn('bg-surface', 'bg-action') === 'bg-action'`;
  - `cn('px-2', undefined, 'px-4') === 'px-4'`;
  - Icon sem label tem `aria-hidden="true"`; com `label="Excluir"` tem `aria-label="Excluir"`;
  - Button `variant="primary"` tem a classe `bg-action`;
  - Button `loading` tem `aria-busy="true"`, está desabilitado e não dispara `onclick`;
  - Button com `href` renderiza um `<a>`;
  - Tab chega ao botão e Enter dispara `onclick`.
- [ ] **Passo 2:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 3:** instalar `phosphor-svelte@3.1.1 tailwind-variants@4.1.0 clsx@2.1.1 tailwind-merge@3.7.3`, criar o `components.json` e rodar `pnpm dlx shadcn-svelte@1.8.2 add button`.
  - A CLI pode tentar escrever variáveis CSS em `layout.css` ou criar `utils.ts`: reverter, porque os tokens são os nossos.
  - Restilizar o botão com as classes acima e implementar o Icon.
  - Importar cada ícone individualmente: `import MagnifyingGlass from 'phosphor-svelte/lib/MagnifyingGlass'` ou o caminho equivalente que a documentação do pacote indicar para tree-shaking.
- [ ] **Passo 4:** rodar os testes, `pnpm run check` e `pnpm run lint`. Esperado: PASS (`no-raw-styles` incluso).
- [ ] **Passo 5:** commit `feat(web): cn, Icon e Button sobre shadcn-svelte`.

### Tarefa 7: Campos de texto e dinheiro

**Arquivos:**
- Criar: `src/lib/utils/money.ts`, `src/lib/utils/money.spec.ts`, `src/lib/components/ui/{label,input,textarea}/*` (gerados e restilizados), `src/lib/components/ui/field/Field.svelte`, `src/lib/components/ui/field/index.ts`, `src/lib/components/ui/money-input/MoneyInput.svelte`, `src/lib/components/ui/money-input/index.ts`, `src/lib/components/ui/field/field.svelte.spec.ts`, `src/lib/components/ui/money-input/money-input.svelte.spec.ts`

**Interfaces:**
- Produz: `parseMoneyInput(text: string): string | null`, que devolve o decimal canônico com 2 casas (`"1234.56"`), ou `null` para entrada inválida ou negativa e para mais de 12 dígitos inteiros (`numeric(14,2)`).
- Produz: `formatMoneyInput(decimal: string): string`. Exemplo: `"1234.5"` resulta em `"1.234,50"`. Reaproveita a lógica de agrupamento de `src/lib/utils/format.ts` se couber, sem duplicar.
- Produz: `Field.svelte` com as props `label: string`, `description?: string`, `error?: string`, `required?: boolean` e `id?: string` (gerado se ausente), mais um snippet `children(props: { id: string; describedBy: string | undefined; invalid: boolean })`. A Etapa 4 liga isso ao Superforms.
- Produz: `MoneyInput.svelte` com as props `value: string | null` (bindable, decimal canônico), `name?: string` e os atributos de input. Ele exibe o valor formatado, aceita digitação livre, normaliza no blur e envia em `name` o decimal canônico por um `<input type="hidden">`. Usa `inputmode="decimal"`, com prefixo visual "R$".

- [ ] **Passo 1:** testes de `money.spec.ts`. Para `parseMoneyInput`:

  | Entrada | Resultado |
  |---|---|
  | `'1.234,56'` | `'1234.56'` |
  | `'R$ 1.234,56'` | `'1234.56'` |
  | `'  12,5 '` | `'12.50'` |
  | `'0,00'` | `'0.00'` |
  | `'007'` | `'7.00'` |
  | `'1234'` | `'1234.00'` |
  | `'1.234'` | `'1234.00'` |
  | `'1234.56'` | `null` (ponto em grupo que não tem 3 dígitos) |
  | `'1,234'` | `null` (3 casas decimais) |
  | `'-5'` | `null` |
  | `''` e `'abc'` | `null` |
  | `'1.000.000.000.000,00'` | `null` (13 dígitos inteiros) |
  | `'999.999.999.999,99'` | `'999999999999.99'` |

  Para `formatMoneyInput('1234.5')`, o resultado é `'1.234,50'`.
- [ ] **Passo 2:** testes de componente:
  - Field com `error="Informe o nome"` faz o input ter `aria-invalid="true"` e um `aria-describedby` que aponta para o elemento do erro;
  - o `<label>` está ligado pelo `for`;
  - `required` mostra um indicador visual e define `aria-required`;
  - MoneyInput: digitar `1234,5` e sair do campo exibe `1.234,50`, deixa o input oculto com `1234.50` e muda o `value` vinculado para `'1234.50'`; digitar `abc` e sair mantém o texto e define `value` como `null`.
- [ ] **Passo 3:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 4:** `shadcn-svelte add label input textarea`, restilizar (borda `border-line-input`, foco `ring-focus`, erro `border-danger`) e implementar `money.ts`, Field e MoneyInput.
- [ ] **Passo 5:** rodar os testes. Esperado: PASS.
- [ ] **Passo 6:** commit `feat(web): Label, Input, Textarea, Field e MoneyInput`.

### Tarefa 8: Controles de escolha

**Arquivos:**
- Criar: `src/lib/components/ui/{checkbox,radio-group,switch,select}/*` (gerados e restilizados) e um `*.svelte.spec.ts` por componente

**Interfaces:**
- Produz: os componentes no formato do shadcn-svelte (`Checkbox`, `RadioGroup.Root` e `.Item`, `Switch`, `Select.Root`, `.Trigger`, `.Content` e `.Item`), restilizados. Estado marcado usa `bg-action` e `text-on-action`; desabilitado tem opacidade reduzida e `cursor-not-allowed`. Todos funcionam dentro de `Field`.

- [ ] **Passo 1:** testes:
  - espaço marca o Checkbox, e um `form` com `name="aceite"` envia `on`;
  - setas mudam a opção do RadioGroup;
  - Enter abre o Select, as setas navegam, Enter escolhe e o `<input>` oculto recebe o valor;
  - o Switch tem `role="switch"` e `aria-checked`.
- [ ] **Passo 2:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 3:** `shadcn-svelte add checkbox radio-group switch select` e restilizar.
- [ ] **Passo 4:** rodar os testes e `pnpm run test:e2e` (CSP). Esperado: PASS.
- [ ] **Passo 5:** commit `feat(web): Checkbox, RadioGroup, Switch e Select`.

### Tarefa 9: Camadas flutuantes

**Arquivos:**
- Criar: `src/lib/components/ui/{dropdown-menu,tooltip,dialog,sheet,popover}/*` (gerados e restilizados) e um `*.svelte.spec.ts` por componente

**Interfaces:**
- Produz: os componentes no formato do shadcn-svelte, restilizados. Superfície `bg-surface-raised`, borda `border-line`, sombra `--shadow-popover` (menus, tooltip e popover) ou `--shadow-modal` (Dialog e Sheet), raio `--radius-lg`, animação de `--duration-base`. O Sheet aceita `side: 'left' | 'right'` (padrão `'right'`). A Tarefa 13 usa `side="left"` para o menu no celular.

- [ ] **Passo 1:** testes:
  - Dialog aberto por um botão fecha com Esc, e o foco volta ao botão;
  - Tab não sai do Dialog enquanto ele está aberto;
  - o Sheet se comporta igual;
  - as setas navegam no DropdownMenu e Esc o fecha;
  - o Tooltip aparece no foco do teclado (não só no hover), com `role="tooltip"`.
- [ ] **Passo 2:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 3:** `shadcn-svelte add dropdown-menu tooltip dialog sheet popover` e restilizar.
- [ ] **Passo 4:** rodar os testes e `pnpm run test:e2e`. Esperado: PASS.
- [ ] **Passo 5:** commit `feat(web): DropdownMenu, Tooltip, Dialog, Sheet e Popover`.

### Tarefa 10: Exibição de dados

**Arquivos:**
- Criar: `src/lib/components/ui/{card,badge,table,pagination}/*` (gerados e restilizados), `src/lib/components/ui/status-pill/StatusPill.svelte`, `src/lib/components/ui/status-pill/index.ts`, `src/lib/utils/pagination.ts`, `src/lib/utils/pagination.spec.ts`, `src/lib/features/proposals/status.ts`, e os testes de componente de StatusPill, Table e Pagination

**Interfaces:**
- Produz, em `status.ts`:
  - `PROPOSAL_STATUSES = ['draft', 'sent', 'viewed', 'approved', 'rejected', 'expired'] as const` e `type ProposalStatus`;
  - `PROPOSAL_STATUS_LABEL: Record<ProposalStatus, string>` = Rascunho, Enviada, Visualizada, Aprovada, Rejeitada e Expirada.
- Produz: `StatusPill.svelte` com a prop `status: ProposalStatus`, que renderiza um ponto `bg-status-<s>` e o rótulo. O ponto tem `aria-hidden`; o rótulo é o texto acessível.
- Produz: `getPageItems(current: number, total: number): Array<number | 'ellipsis'>`, com no máximo 7 itens e sempre a primeira e a última página.
- Produz: Table (o markup do shadcn) com valores numéricos em `tabular-nums text-right`, mais `Pagination` com as props `page: number` (bindable), `total: number` e `label?: string` (padrão `'Paginação'`).

- [ ] **Passo 1:** testes de `getPageItems`:
  - `(1, 1)` resulta em `[1]`;
  - `(1, 5)` resulta em `[1, 2, 3, 4, 5]`;
  - `(1, 10)` resulta em `[1, 2, 3, 4, 5, 'ellipsis', 10]`;
  - `(5, 10)` resulta em `[1, 'ellipsis', 4, 5, 6, 'ellipsis', 10]`;
  - `(10, 10)` resulta em `[1, 'ellipsis', 6, 7, 8, 9, 10]`;
  - `(0, 10)` e `(11, 10)` lançam `RangeError`.
- [ ] **Passo 2:** testes de componente:
  - o StatusPill de cada status mostra o rótulo exato, e o ponto tem `aria-hidden`;
  - a página atual da Pagination tem `aria-current="page"`, e clicar em "Próxima" muda `page`;
  - a Table renderiza `<th scope="col">`.
- [ ] **Passo 3:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 4:** `shadcn-svelte add card badge table pagination`, restilizar (Card sem sombra, borda `border-line`, raio `--radius-lg`) e implementar o restante.
- [ ] **Passo 5:** rodar os testes. Esperado: PASS.
- [ ] **Passo 6:** commit `feat(web): Card, Badge, StatusPill, Table e Pagination`.

### Tarefa 11: Retorno ao usuário

**Arquivos:**
- Criar: `src/lib/components/ui/{alert,skeleton,sonner}/*` (gerados e restilizados), `src/lib/components/ui/empty-state/EmptyState.svelte`, `src/lib/components/ui/empty-state/index.ts`, e um `*.svelte.spec.ts` para Alert e EmptyState
- Modificar: `src/routes/+layout.svelte` (montar o `<Toaster />` uma vez)

**Interfaces:**
- Produz: `Alert` com `variant: 'info' | 'success' | 'warning' | 'danger'`, que usa os pares `*-bg` e `*-fg` e um ícone por variante. A variante `danger` tem `role="alert"`; as demais, `role="status"`.
- Produz: `Toaster` (wrapper do svelte-sonner com tokens) e a reexportação de `toast` em `src/lib/components/ui/sonner/index.ts`.
- Produz: `Skeleton` com `aria-hidden="true"` e animação que respeita `--duration-base`.
- Produz: `EmptyState.svelte` com as props `icon: Component`, `title: string`, `description: string` e um snippet opcional `action`.

- [ ] **Passo 1:** testes:
  - `Alert variant="danger"` tem `role="alert"`, e `variant="info"` tem `role="status"`;
  - EmptyState renderiza o título num heading, a descrição e a ação quando ela é passada.
- [ ] **Passo 2:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 3:** `shadcn-svelte add alert skeleton sonner`, restilizar e implementar o EmptyState.
- [ ] **Passo 4:** rodar os testes e `pnpm run test:e2e`. Esperado: PASS.
- [ ] **Passo 5:** commit `feat(web): Alert, Toast, Skeleton e EmptyState`.

### Tarefa 12: Gráfico com tokens e carregado sob demanda

**Arquivos:**
- Criar: `src/lib/components/ui/chart/LineChart.svelte`, `src/lib/components/ui/chart/LazyLineChart.svelte`, `src/lib/components/ui/chart/index.ts`, `src/lib/components/ui/chart/chart.svelte.spec.ts`

**Interfaces:**
- Produz: `type ChartSeries = { key: string; label: string; color: 1 | 2 | 3 | 4 }` e `LineChart.svelte` com as props `data: Record<string, unknown>[]`, `x: string`, `series: ChartSeries[]`, `label: string` (descrição acessível do gráfico) e `formatValue?: (n: number) => string`.
  - A cor vem de `var(--chart-N)`.
  - A série 1 desenha a linha e também a área preenchida com `--selected-marker` (o #60A5FA) a 20% de opacidade.
  - Uma legenda com os rótulos das séries aparece sempre.
- Produz: `LazyLineChart.svelte`, com as mesmas props, que importa `LineChart.svelte` via `import()` e mostra um `Skeleton` enquanto carrega. As telas usam sempre o Lazy.

- [ ] **Passo 1:** testes:
  - o `LazyLineChart` mostra o skeleton e depois um `<svg>` com `aria-label` igual ao `label`;
  - a legenda contém o rótulo de cada série.
- [ ] **Passo 2:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 3:** implementar com LayerChart 2.17.0.
- [ ] **Passo 4:** rodar os testes e `pnpm run build`. Conferir no relatório que `layerchart` está num chunk separado, ausente do chunk de entrada. Esperado: PASS.
- [ ] **Passo 5:** commit `feat(web): gráfico de linha com tokens e carregamento sob demanda`.

### Tarefa 13: Layout autenticado

**Arquivos:**
- Criar: `src/lib/components/layout/{AppShell,Sidebar,Header,PageHeader,Breadcrumbs}.svelte`, `src/lib/components/layout/index.ts`, `src/lib/components/layout/nav.ts`, e `src/lib/components/layout/layout.svelte.spec.ts`

**Interfaces:**
- Produz: `type NavItem = { label: string; href: string; icon: Component }` e `type NavSection = { label?: string; items: NavItem[] }`.
- Produz: `AppShell.svelte` com as props `nav: NavSection[]` e `currentPath: string`, mais os snippets `header` (opcional) e `children`.
  - Até 767 px: o Sidebar vira um `Sheet side="left"`, aberto pelo botão "Abrir menu" do Header.
  - De 768 a 1023 px: o Sidebar fica recolhido em 64 px, só com ícones e um Tooltip com o rótulo.
  - A partir de 1024 px: o Sidebar fica fixo em 240 px.
- Produz: o item ativo do `Sidebar`, que vale quando `currentPath === href` ou `currentPath` começa com `href + '/'`. Ele tem `aria-current="page"`, fundo `bg-selected`, texto `text-on-selected`, um marcador `bg-selected-marker` de 2 px à esquerda e ícone com `weight="fill"`.
- Produz: `Header.svelte` com o Wordmark, um espaço reservado para o seletor de empresa (snippet `tenant`), o `ThemeSwitcher` (Tarefa 4) e um snippet `user`.
- Produz: `PageHeader.svelte` com as props `title: string` e `description?: string`, mais um snippet `actions`. O título é um `<h1>` truncado com reticências, com `title` igual ao texto completo.
- Produz: `Breadcrumbs.svelte` com a prop `items: { label: string; href?: string }[]`, dentro de `<nav aria-label="Trilha">`. O último item tem `aria-current="page"`.

- [ ] **Passo 1:** testes:
  - o item com `href="/t/x/clientes"` fica ativo quando `currentPath="/t/x/clientes/123"`, e o item `/t/x` não fica ativo nesse caso;
  - em viewport de 375 px, o menu não aparece até clicar em "Abrir menu" e fecha com Esc;
  - um PageHeader com título de 200 caracteres a 375 px tem `scrollWidth <= clientWidth` e `title` com o texto completo;
  - o último item do Breadcrumbs tem `aria-current="page"`.
- [ ] **Passo 2:** rodar os testes. Esperado: FAIL.
- [ ] **Passo 3:** implementar, usando Sheet (Tarefa 9), Tooltip, Icon e Wordmark.
- [ ] **Passo 4:** rodar os testes. Esperado: PASS.
- [ ] **Passo 5:** commit `feat(web): AppShell, Sidebar, Header, PageHeader e Breadcrumbs`.

### Tarefa 14: Catálogo `/dev/ui`, página inicial e testes de ponta a ponta

**Arquivos:**
- Criar: `src/routes/dev/ui/+page.server.ts`, `src/routes/dev/ui/+page.svelte`, `src/routes/dev/ui/sections/*.svelte` (uma seção por grupo de componentes), `tests/e2e/catalog.e2e.ts`, `tests/e2e/theme.e2e.ts`
- Modificar: `.env.example`, `src/routes/+page.svelte`, `tests/e2e/home.e2e.ts`

**Interfaces:**
- Consome: todos os componentes das tarefas 6 a 13, `collectCspViolations` e `isCatalogEnabled` (Tarefa 1) e `THEME_COOKIE` (Tarefa 4).
- Produz: o `load` de `/dev/ui`, que lança `error(404)` quando `isCatalogEnabled(dev, UI_CATALOG)` é falso.

- [ ] **Passo 1:** escrever os E2E:
  - `catalog.e2e.ts`, no servidor `catalog`: com o axe (`@axe-core/playwright`, tags `wcag2a`, `wcag2aa`, `wcag21aa` e `wcag22aa`), `/dev/ui` não tem violações nos temas `light` e `dark` (cookie definido antes da navegação) e não tem violação de CSP. A 375, 768 e 1280 px, o exemplo de AppShell não gera rolagem horizontal (`document.documentElement.scrollWidth <= innerWidth`). Com `reducedMotion: 'reduce'`, `getComputedStyle(document.documentElement).getPropertyValue('--duration-base').trim() === '0ms'`.
  - `theme.e2e.ts`, no servidor `prod`: o HTML de resposta de `/` com o cookie `moxeva-theme=dark` já contém `data-theme="dark"` (sem piscar, verificado pelo `request.get`, sem executar JS); escolher "Escuro" no seletor e recarregar mantém `data-theme="dark"`.
  - No servidor `prod`, `/dev/ui` responde 404.
  - `home.e2e.ts`: o título é `Moxeva — Gestão comercial`, e não há violação de CSP.
- [ ] **Passo 2:** rodar `pnpm run test:e2e`. Esperado: FAIL.
- [ ] **Passo 3:** implementar o catálogo, com uma seção por tarefa (formulário, escolha, camadas, dados, retorno, gráfico e layout). Cada componente aparece em todos os seus estados, e os dados de exemplo ficam sob o rótulo visível "Exemplo". A página inicial passa a ter Wordmark, tagline, status da API e tokens. Documentar `UI_CATALOG` no `.env.example`, comentado e com aviso de nunca usar em produção.
- [ ] **Passo 4:** rodar `pnpm run test:e2e`, `pnpm exec vitest --run`, `pnpm run check` e `pnpm run lint`. Esperado: tudo PASS.
- [ ] **Passo 5:** commit `feat(web): catálogo /dev/ui, página inicial com a marca e E2E de acessibilidade, tema e CSP`.

### Tarefa 15: Medição, documentação e verificação final

**Arquivos:**
- Criar: `apps/web/scripts/report-bundle.mjs`
- Modificar: `docs/security/security-test-results.md`, `docs/security/security-checklist.md`, `docs/security/security-architecture.md` (seção CSP), `README.md` (status e comandos), `docs/setup/ambiente-de-desenvolvimento.md` (Chromium e `UI_CATALOG`), `package.json` (script `bundle:report`)

**Interfaces:**
- Produz: `pnpm run bundle:report`, que lê `.svelte-kit/output/client/.vite/manifest.json` depois do build e imprime, para `/` e `/dev/ui`, o JavaScript inicial (entrada mais imports estáticos) em bytes gzip.

- [ ] **Passo 1:** implementar o script e rodá-lo depois de `pnpm run build`. Esperado: uma tabela com os dois valores.
- [ ] **Passo 2:** registrar em `security-test-results.md`, com a data:
  - os números do bundle, como referência do orçamento (design, seção 8);
  - o resultado da sondagem de CSP (Tarefa 1);
  - axe sem violações;
  - contraste verificado;
  - os comandos executados.

  Atualizar a checklist, a arquitetura de segurança (estado final da CSP), o README e o guia de ambiente.
- [ ] **Passo 3:** verificação completa, a partir da raiz: `cargo` não muda nesta etapa. Em `apps/web`: `pnpm run check`, `pnpm run lint`, `pnpm exec vitest --run` e `pnpm run test:e2e`. Esperado: tudo PASS, sem aviso novo.
- [ ] **Passo 4:** subir API e web (`scripts/api.ps1 serve` e `pnpm web:dev`), abrir `/` e `/dev/ui` no navegador e conferir os dois temas e a largura de 375 px. Anotar no relatório o que foi visto.
- [ ] **Passo 5:** commit `docs: resultados da Etapa 3 e orçamento de bundle`.
