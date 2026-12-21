# ADR-0016 — CSP: atributos `style` inline liberados, scripts e blocos `<style>` não

- **Status:** aceita (2026-12-21), autorizada antes da medição (design da Etapa 3, seção 12)
- **Relacionada:** ADR-0001 (BFF), [docs/specs/etapa-3-design-system.md](../specs/etapa-3-design-system.md)

## Contexto
A CSP tinha `style-src 'self'`, que bloqueia também atributos `style="…"`. Os primeiros testes E2E em navegador real (Etapa 3, Tarefa 1) mediram as violações no build de produção:

| Origem | Atributo bloqueado | Efeito do bloqueio |
|---|---|---|
| SvelteKit, anunciador de rotas (`#svelte-announcer`) | `position: absolute; … clip: rect(0 0 0 0); …` | o elemento que lê o título da página para leitores de tela deixa de ficar escondido e pode mostrar o título como texto solto após navegar |
| bits-ui, inputs ocultos de Select e Checkbox com `name` | `position: absolute; width: 1px; … overflow: hidden; …` | os inputs ocultos ficam visíveis |
| `app.html` do próprio projeto | `display: contents` | corrigido trocando por classe |

Todas as violações eram de **atributos**; nenhuma de bloco `<style>` nem de script. LayerChart e svelte-sonner aplicam estilos por JavaScript (CSSOM), o que a CSP não bloqueia.

## Decisão
- Acrescentar **somente** `style-src-attr 'unsafe-inline'`.
- `script-src` e `style-src` (que cobre blocos `<style>` e folhas de estilo) continuam sem `unsafe-inline` e sem `unsafe-eval`. Um teste E2E (`tests/e2e/home.e2e.ts`) verifica cada diretiva.
- Alternativa descartada: `'unsafe-hashes'` com os hashes exatos. Estilos com valores calculados em tempo de execução (posição de tooltip, altura de toast) não podem ser listados, e os hashes mudariam a cada atualização das bibliotecas.

## Consequências
- Risco aceito: um atributo `style` injetado não executa código e, sem seletores, não consegue ler dados da página. O pior caso é alterar a aparência de um elemento (sobrepor ou esconder conteúdo). A proteção principal contra injeção continua sendo o escape automático do Svelte e a CSP de scripts.
- Teste E2E `tests/e2e/csp.e2e.ts` falha se surgir qualquer violação de CSP nas páginas testadas.
- Revisar esta ADR se o SvelteKit e o bits-ui deixarem de usar atributos `style`.
