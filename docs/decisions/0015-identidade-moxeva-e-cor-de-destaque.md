# ADR-0015 — Identidade: Moxeva e azul #60A5FA como cor de apoio

- **Status:** aceita (2026-12-21)
- **Resolve:** decisão em aberto D15
- **Detalhes:** [docs/specs/etapa-3-design-system.md](../specs/etapa-3-design-system.md), seção 4

## Contexto
O produto precisava de nome e de uma cor de destaque para fechar os tokens do Design System. A escolha foi um azul suave, no tom exato #60A5FA. Esse tom tem só 2,54:1 de contraste sobre branco: com texto branco por cima ele reprova no WCAG (mínimo 4,5:1), e sozinho como elemento gráfico também (mínimo 3:1).

## Decisão
- Nome: **Moxeva Gestão comercial**. "Moxeva" é a marca; "Gestão comercial" é a descrição, usada em título da aba, login e rodapé da proposta.
- Forma B, escolhida entre duas comparadas lado a lado: **#60A5FA como cor de apoio** e ação principal num azul mais firme da mesma família.
  - Tema claro: botão e links `#2F6BC4` com texto branco (5,22:1); hover `#2757A3` (7,05:1); foco, linhas de gráfico e pontos de status `#3B82F6` (3,68:1); #60A5FA só como marcador ao lado de texto que já informa o estado, ou como preenchimento.
  - Tema escuro: #60A5FA é o botão, com texto `#172554` (5,78:1), e o anel de foco (6,88:1).
- Neutros na escala de pedra (cinza levemente quente).

## Consequências
- Os valores vivem só em `apps/web/src/lib/styles/tokens.css`; trocar a cor no futuro é editar esse arquivo.
- Um teste automatizado verifica o contraste de cada par de tokens nos dois temas.
- #60A5FA é idêntico ao `blue-400` padrão do Tailwind. A identidade própria vem do conjunto (neutros quentes, tipografia, bordas finas, a proposta como documento), não da cor isolada.
