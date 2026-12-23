# Etapa 3 — Design System do Moxeva

- **Status:** rascunho para aprovação (2026-12-21)
- **Base:** relatório da Etapa 1, seção 9 ([etapa-1-relatorio-de-planejamento.md](../planning/etapa-1-relatorio-de-planejamento.md)); ADR-0004 (ícones) e ADR-0005 (tipografia)
- **Resolve:** decisão em aberto D15 (nome e cor), registrada na ADR-0015

## 1. Intenção

O produto se chama **Moxeva Gestão comercial**. A Etapa 3 cria a identidade visual e a base de interface sobre a qual todas as telas das etapas 4 a 6 serão construídas: tokens, tipografia, temas, ícones, componentes e o layout da área autenticada.

O porquê: a aparência deve ser de SaaS comercial feito por equipe profissional, não de dashboard genérico; e a base precisa ser **fácil de manter e com bom desempenho**. O repositório é portfólio: quem avalia o código vai olhar a organização dos estilos tanto quanto a tela.

## 2. Objetivos, não objetivos e antiobjetivos

**Objetivos**
- Um único lugar define cada decisão visual (cor, espaço, fonte, raio, sombra, movimento). Trocar a cor de destaque é editar um arquivo.
- Componentes só usam tokens com nome de função ("texto secundário", "borda", "ação principal"), nunca uma cor ou medida solta.
- Tema claro completo e tema escuro funcional, os dois com contraste WCAG 2.2 AA verificado por teste automatizado.
- Todos os componentes da lista da seção 7 com estados (hover, foco visível, ativo, desabilitado, carregando, erro), teclado e rótulos acessíveis.
- Layout da área autenticada (sidebar, cabeçalho, cabeçalho de página) responsivo de desktop a smartphone.
- Página interna de catálogo (`/dev/ui`) que mostra cada componente em cada estado, nos dois temas.

**Não objetivos (ficam para depois)**
- Telas de negócio reais (login, clientes, propostas, dashboard): etapas 4 e 5.
- Integração de formulários com Superforms e Zod: entra na Etapa 4, junto com o primeiro formulário real. Os componentes de campo já nascem prontos para ela (rótulo, descrição e erro ligados por `aria-describedby`).
- Paleta de comandos (Ctrl+K): etapa de refinamento.
- Logotipo desenhado: por enquanto, marca só com o nome escrito (ver 4.6).

**Antiobjetivos (fracasso mesmo que funcione)**
- Parecer o shadcn padrão com outra cor.
- Gradientes, glassmorphism, sombras em tudo, cantos muito arredondados, emojis no lugar de ícones.
- Cores ou medidas literais espalhadas pelos componentes (`bg-blue-500`, `#60A5FA`, `p-[13px]`).
- Afrouxar a CSP para encaixar uma biblioteca sem decisão registrada.
- Indicadores ou gráficos com números inventados apresentados como reais. O catálogo pode ter dados de exemplo, sempre rotulados como tal.

## 3. Restrições

- Stack obrigatória: Svelte 5, SvelteKit 3.5, Tailwind 4, shadcn-svelte (código copiado para o projeto), `phosphor-svelte` (ADR-0004), Inter Variable (ADR-0005), LayerChart para gráficos.
- CSP atual (`apps/web/vite.config.ts`): `script-src 'self'` e `style-src 'self'`, com nonce gerado pelo SvelteKit. Nada de `unsafe-inline` nem `unsafe-eval`.
- Fontes e ícones servidos pelo próprio app (`font-src 'self'`). Nada de CDN.
- Não adicionar dependência sem necessidade; cada uma é verificada (versão, compatibilidade com Svelte 5 e Kit 3, manutenção) antes de instalar.
- Desenvolvimento local no Windows sem Docker (ADR-0013).

## 4. Identidade visual

### 4.1 Direção

"Precisão comercial": um instrumento de trabalho confiável. Base neutra levemente quente (tons de pedra), uma única família de azul, bordas finas em vez de sombras, números como protagonistas. A peça de assinatura é a proposta renderizada como documento (Etapa 5); a Etapa 3 deixa os tokens prontos para ela.

### 4.2 Cor de destaque — forma B

Escolhida: **#60A5FA como cor de apoio**, com a ação principal num azul mais firme da mesma família.

Valores verificados com script de contraste (WCAG 2.x), em 2026-12-21:

| Token primitivo | Hex | OKLCH | Uso principal |
|---|---|---|---|
| `accent-50` | #EFF6FF | 97.0% 0.014 254.6 | Fundo de item selecionado (claro) |
| `accent-100` | #DBEAFE | 93.2% 0.032 255.6 | Fundo de destaque suave |
| `accent-200` | #BFDBFE | 88.2% 0.057 254.1 | Texto selecionado (escuro) |
| `accent-300` | #93C5FD | 80.9% 0.096 251.8 | Links (escuro) |
| `accent-400` | **#60A5FA** | 71.4% 0.143 254.6 | **Cor de apoio** (ver regra abaixo); botão no escuro |
| `accent-500` | #3B82F6 | 62.3% 0.188 259.8 | Anel de foco, linhas de gráfico e pontos de status (claro) |
| `accent-600` | #2F6BC4 | 53.6% 0.152 258.4 | **Botão principal e links (claro)** |
| `accent-700` | #2757A3 | 46.6% 0.134 259.3 | Hover do botão principal (claro) |
| `accent-800` | #1E3A8A | 37.9% 0.138 265.5 | Texto de item selecionado (claro) |
| `accent-950` | #172554 | 28.2% 0.087 267.9 | Texto sobre o botão (escuro); fundo selecionado (escuro) |

**Regra do #60A5FA no tema claro.** Sobre branco ele tem contraste de **2,54:1**, abaixo do mínimo de 3:1 para elementos gráficos. Por isso, no tema claro ele **nunca é o único sinal de nada**: aparece como marcador ao lado de um texto que já diz o estado (barra do item selecionado, junto com o fundo `accent-50` e o texto `accent-800`), como preenchimento de área em gráficos cuja linha usa `accent-500`, e em ilustrações. Foco, linhas de gráfico e pontos de status usam `accent-500` (3,68:1). No tema escuro o #60A5FA passa com folga (6,88:1) e vira a cor principal.

### 4.3 Neutros

Escala de pedra (`stone-50` a `stone-950`, os valores do Tailwind), em OKLCH. Matiz levemente quente: diferencia do cinza-azulado padrão do shadcn e cansa menos em uso prolongado.

### 4.4 Tokens semânticos e contrastes medidos

Componentes consomem só esta camada. O tema escuro redefine só estes tokens.

| Token | Claro | Escuro | Contraste medido |
|---|---|---|---|
| `--bg` | stone-50 | stone-950 | — |
| `--surface` | branco | stone-900 | — |
| `--surface-raised` | branco + sombra | stone-800 | — |
| `--border` | stone-200 | stone-800 | decorativa |
| `--border-input` | stone-500 | stone-500 | 4,80 / 3,65 (mín. 3) |
| `--text` | stone-900 | stone-100 | 17,49 / 18,11 |
| `--text-muted` | stone-600 | stone-400 | 7,63 / 6,93 |
| `--text-subtle` (metadados) | stone-500 | stone-400 | 4,80 e 4,59 sobre `--bg` / 7,83 |
| `--action` / `--on-action` | accent-600 / branco | accent-400 / accent-950 | 5,22 / 5,78 |
| `--action-hover` | accent-700 | accent-300 | 7,05 / verificar no teste |
| `--link` | accent-600 | accent-300 | 5,22 e 5,00 sobre `--bg` / 9,70 |
| `--selected-bg` / `--selected-fg` | accent-50 / accent-800 | accent-950 / accent-200 | 9,52 / 10,34 |
| `--selected-marker` | accent-400 | accent-400 | decorativo no claro (ver 4.2) |
| `--focus-ring` | accent-500 | accent-400 | 3,68 / 6,88 (mín. 3) |
| `--status-{draft,sent,viewed,approved,rejected,expired}` (rótulos em português) | ver 4.5 | ver 4.5 | ≥ 4,5 para o rótulo |
| `--chart-1` … `--chart-4` | accent-500 primeiro | accent-400 primeiro | ≥ 3 contra `--surface` |

Combinações que **falharam** e foram descartadas: `stone-400` como borda de campo no claro (2,52), `stone-600` como borda de campo no escuro (2,29), `stone-500` como texto no escuro (3,65), #60A5FA com texto branco (2,54).

### 4.5 Status de propostas

Sempre **ponto + rótulo**, nunca só cor. Cores dessaturadas: rascunho (pedra), enviada (azul `accent-500`), visualizada (violeta), aprovada (verde), rejeitada (vermelho), expirada (âmbar). Os tons exatos de verde, vermelho, âmbar e violeta ficam a cargo de quem implementa, com uma condição: o teste de contraste (seção 8) precisa passar para rótulo ≥ 4,5:1 e ponto ≥ 3:1, nos dois temas.

### 4.6 Marca

Por enquanto, **marca só com o nome**: "Moxeva" em Inter 600, com espaçamento entre letras levemente negativo. "Gestão comercial" aparece como descrição no título da aba (`Moxeva — Gestão comercial`), na tela de login e no rodapé da proposta pública, mas não na sidebar. Favicon: monograma "M" branco num quadrado `accent-600` com raio pequeno, em SVG. Um logotipo desenhado pode substituir isso depois sem mexer em componentes.

### 4.7 Tipografia

Inter Variable (ADR-0005), só os subconjuntos `latin` e `latin-ext` (cobrem o português), com `font-display: swap` e pré-carregamento do arquivo latino. Recursos tipográficos: `"cv11", "ss01"` no corpo; `"tnum"` (algarismos de largura fixa) em todo valor numérico (dinheiro, quantidade, data, indicador).

| Papel | Tamanho / peso |
|---|---|
| Título de página | 22 / 600 |
| Subtítulo e título de seção | 16 / 600 |
| Corpo | 14 / 400 |
| Texto secundário e label | 13 / 400 e 13 / 500 |
| Metadado | 12 / 400 |
| Valor financeiro | 14 a 28 / 600, tabular, alinhado à direita, "R$" em peso menor |
| Indicador (KPI) | 28 / 600, tabular |

### 4.8 Demais escalas

- **Espaçamento:** escala de 4 px (a nativa do Tailwind). Proibido valor arbitrário fora dela sem comentário justificando.
- **Raio:** 4 px (selos), 6 px (controles), 8 px (painéis e modais), total (pílulas e avatares).
- **Sombra:** só duas, para camadas flutuantes: `popover` e `modal`. Painéis em fluxo usam borda de 1 px.
- **Movimento:** 120 ms (hover e foco) e 180 ms (abrir e fechar), curva de saída. Tudo desligado com `prefers-reduced-motion`.
- **Ícones:** 16 (inline e tabelas), 20 (navegação e botões), 24 (estados vazios). Peso `regular`; `fill` só no item ativo da navegação.
- **Breakpoints:** os do Tailwind (640, 768, 1024, 1280, 1536).

## 5. Abordagens consideradas

**Cor (decidida):** três tons de azul suave foram comparados lado a lado, e o escolhido foi outro: #60A5FA. Duas formas de usá-lo foram comparadas: (A) #60A5FA no botão com texto escuro, mais leve e com mais personalidade; (B) #60A5FA como apoio, com botão num azul mais firme e texto branco, mais convencional. **Escolhida: B.**

**Como construir os componentes (aprovado na Etapa 1):**
1. **shadcn-svelte copiado para o projeto e restilizado com os tokens (escolhida).** Acessibilidade e teclado vêm prontos do bits-ui; o código fica 100% nosso e editável. Risco: parecer shadcn padrão; mitigado porque todo estilo passa pelos tokens e pela direção visual acima.
2. **bits-ui direto, sem o gerador do shadcn.** Mesmo resultado com mais trabalho manual, sem vantagem clara.
3. **Componentes do zero.** Controle total, mas reimplementar foco, teclado e ARIA de menus, diálogos e selects é caro e arriscado. Descartada.

**Tema claro/escuro (decisão de quem escreve este documento):**
1. **Cookie lido no servidor, sem script (escolhida).** O hook do servidor lê o cookie `theme` (`light`, `dark` ou ausente) e escreve `data-theme` no `<html>` antes de enviar a página. Sem cookie, o CSS segue `prefers-color-scheme`. Não pisca na carga, não precisa de script inline (compatível com a CSP) e dispensa a dependência `mode-watcher` prevista na Etapa 1.
2. `mode-watcher`. Injeta script inline para evitar a piscada, o que exigiria liberar hash ou nonce na CSP. Mais uma dependência para o mesmo resultado.

## 6. Arquitetura dos estilos

- `apps/web/src/lib/styles/tokens.css`: primitivos (escalas de pedra e azul e cores de status) e tokens semânticos, em `:root`, `[data-theme="dark"]` e `@media (prefers-color-scheme: dark)` para quem não escolheu tema. Único arquivo com valores de cor.
- `apps/web/src/lib/styles/theme.css`: `@theme inline` do Tailwind 4 mapeando os tokens semânticos para utilitários (`bg-surface`, `text-muted`, `border-input`, `bg-action`…), mais fontes, raios, sombras e durações. As cores padrão do Tailwind são desligadas (`--color-*: initial`), então `bg-blue-500` nem existe: o próprio build impede cor solta.
- `apps/web/src/routes/layout.css`: só importa Tailwind e os dois arquivos acima.
- Variante `dark:` do Tailwind: evitada. O tema escuro é resolvido pelos tokens; um componente que precise de `dark:` indica token faltando.
- Classes de componente com um objeto de variantes tipado por componente e `cn()` (`clsx` + `tailwind-merge`). O `tailwind-variants`, usado na Etapa 3, saiu na Etapa 4: ocupava 43 KB (sem gzip) em toda página para montar as classes do botão e do selo.

## 7. Componentes e layout

Em `apps/web/src/lib/components/ui/` (base shadcn-svelte restilizada) e `apps/web/src/lib/components/layout/`:

- **Formulário:** Button (principal, secundário, fantasma, perigo, só ícone, carregando), Input, Textarea, Select, Checkbox, Radio, Switch, Label, Field (rótulo + descrição + erro com ARIA), campo de dinheiro (máscara pt-BR; o valor enviado é texto decimal, nunca `number`, coerente com `formatCurrency`).
- **Sobreposição:** DropdownMenu, Tooltip, Dialog, Sheet (gaveta no mobile), Popover.
- **Dados:** Table (cabeçalho fixo, ordenação visual, linha selecionável, estado vazio e skeleton), Pagination, Badge, StatusPill (ponto + rótulo), Card/Panel, Chart (LayerChart com cores dos tokens).
- **Retorno ao usuário:** Alert, Toast (`svelte-sonner`), Skeleton, EmptyState (título, uma linha e ação principal).
- **Navegação e layout:** AppShell, Sidebar, Header (com espaço para o seletor de empresa da Etapa 4, menu do usuário e seletor de tema), PageHeader (título, descrição, ações), Breadcrumbs.
- **Icon:** wrapper do `phosphor-svelte` que padroniza tamanho, peso e `aria-hidden`.

Responsividade do AppShell: desktop com sidebar fixa de 240 px; tablet (768–1023) com sidebar recolhida em ícones de 64 px e rótulo em tooltip; smartphone (< 768) com sidebar virando gaveta (Sheet) aberta por botão no cabeçalho.

**O que a Etapa 3 entrega em tela:**
- `/dev/ui`: catálogo com cada componente em cada estado, alternância de tema e um exemplo do AppShell. Fica ligado em `pnpm dev` e, fora dele, só com a variável `UI_CATALOG=enabled`, que nunca é definida em produção; sem ela, a rota responde 404. A variável existe porque, em modo de desenvolvimento, o SvelteKit relaxa a CSP de estilos para o Vite, e os testes do catálogo precisam rodar contra o build de produção, com a CSP real. Dados de exemplo rotulados como "exemplo".
- `/`: a página atual vira uma página de marca simples, com os tokens aplicados e o status da API.
- Nenhuma rota de negócio (`/t/[slug]/…`). Elas nascem nas etapas 4 e 5 já usando o AppShell.

## 8. Qualidade, testes e desempenho

- **Teste de contraste dos tokens (Vitest, sem navegador):** lê `tokens.css`, resolve cada par declarado (texto e fundo, nos dois temas) e falha abaixo de 4,5:1 para texto e 3:1 para elementos gráficos. A tabela da seção 4.4 vira a lista de pares do teste. Assim nenhuma mudança futura de cor quebra o contraste sem o CI avisar.
- **Teste contra cor solta:** o build já impede utilitários de cor do Tailwind (seção 6). Além disso, uma regra de lint ou teste procura hex, `rgb(` e `oklch(` fora de `tokens.css`.
- **Testes de componente (Vitest em modo navegador):** teclado, foco visível, ARIA e estados de Button, Field, Dialog, DropdownMenu, Select, Table e Sidebar.
- **E2E (Playwright):** `/dev/ui` sem violações do axe nos dois temas; troca de tema sem piscar e persistida por cookie; AppShell nas larguras de 375, 768 e 1280 px; `/dev/ui` responde 404 no build de produção sem `UI_CATALOG`; a página carrega sem violação de CSP (console sem erro).
- **Desempenho:**
  - Ícones importados um a um (tree-shaking); nada de importar a biblioteca inteira.
  - Fonte: só latin e latin-ext, arquivo latino pré-carregado.
  - Orçamento de JavaScript inicial por rota medido no build e registrado em `security-test-results.md`; o número de referência é definido na primeira medição, e ultrapassá-lo exige justificativa.
  - LayerChart carregado sob demanda, só nas telas com gráfico.

## 9. Decisões tomadas por quem escreve este documento (corrigíveis)

Valem junto com a aprovação deste documento. As duas primeiras mudam o plano da Etapa 1 (que previa `mode-watcher` e classe `.dark`) e são fundação: revertê-las depois dos componentes prontos significa refazer quase tudo.


1. Tema por cookie lido no servidor, sem `mode-watcher` (seção 5).
2. Marca só com o nome e favicon com monograma até existir logotipo (4.6).
3. Tokens com nomes em inglês (`--text-muted`, `--action`), coerentes com o restante do código; textos da interface em português.
4. Cores padrão do Tailwind desligadas para forçar o uso dos tokens (seção 6).
5. `/dev/ui` só em desenvolvimento, em vez de Storybook.
6. `@axe-core/playwright` como dependência de teste para acessibilidade.

## 10. Deixado a quem implementa

- Versões exatas das dependências (bits-ui via shadcn-svelte, `clsx`, `tailwind-merge`, `@fontsource-variable/inter`, `phosphor-svelte`, `svelte-sonner`, `layerchart`, `@axe-core/playwright`), cada uma verificada antes de instalar.
- Tons exatos de status e de gráfico, dentro das regras da seção 8.
- Detalhes de espaçamento interno de cada componente, dentro da escala.

## 11. Riscos

- **CSP e estilos inline.** `style-src 'self'` bloqueia atributos `style="…"`, seja no HTML vindo do servidor, seja aplicados com `setAttribute`. Alterar `element.style` por JavaScript não é bloqueado. Bibliotecas obrigatórias podem emitir atributos de estilo: inputs ocultos do bits-ui em Select, Checkbox e Switch, camadas e tooltips do LayerChart, toasts do svelte-sonner. O próprio `app.html` tem `<div style="display: contents">`, que vira classe. O primeiro passo da implementação é um teste rápido: instalar essas bibliotecas, renderizar e ler o console. Decisão sobre o que fazer se houver bloqueio: ver seção 12.
- **Compatibilidade com SvelteKit 3.** O gerador do shadcn-svelte pode assumir convenções do Kit 2 (alias `$lib`, que aqui virou `#lib`). Se gerar caminhos errados, os componentes são ajustados à mão depois de copiados.
- **Navegador para testes.** Testes de componente e E2E usam o Chromium do Playwright (cerca de 170 MB); download autorizado (seção 12).

## 12. Respostas (2026-12-21)

- **CSP:** se o teste rápido mostrar que alguma biblioteca obrigatória usa atributos `style`, liberar **somente** `style-src-attr 'unsafe-inline'`. `script-src` e `style-src` (blocos `<style>` e folhas de estilo) continuam sem `unsafe-inline`. A mudança é registrada numa ADR com as bibliotecas que a exigiram. Se o teste não mostrar bloqueio, nada muda.
- **Chromium:** download autorizado nesta máquina. Testes de componente e E2E rodam localmente a cada componente, além de no CI.
