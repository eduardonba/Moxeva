# ADR-0004 — Ícones com `phosphor-svelte`

- **Status:** aceita (2026-12-20)

## Contexto
A lista inicial de requisitos indica `@phosphor-icons/svelte`, que não existe no registro npm (E404 em 2026-12-20). O pacote Svelte do Phosphor é `phosphor-svelte` (3.1.1, compatível com Svelte 5, com link no site oficial do Phosphor).

## Decisão
Usar `phosphor-svelte` como biblioteca única de ícones. Peso `regular` em todo o produto; `fill` só para o item ativo da navegação. Tamanhos 16/20/24 via wrapper `<Icon>`.

## Consequências
- Nenhuma outra biblioteca de ícones e nenhum emoji como ícone.
- Importar ícones individualmente para manter o bundle pequeno.
