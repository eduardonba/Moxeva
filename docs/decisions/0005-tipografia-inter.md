# ADR-0005 — Tipografia: Inter Variable

- **Status:** aceita (2026-12-20)

## Contexto
Opções avaliadas: Inter e Geist. Geist é fortemente associada à identidade da Vercel, e o pacote npm `geist` depende de Next.js.

## Decisão
Inter Variable, self-hosted via `@fontsource-variable/inter` (licença OFL), com `font-feature-settings: "tnum", "cv11", "ss01"` para algarismos tabulares e alternativas de desenho. Fonte monoespaçada do sistema só para códigos e identificadores.

## Consequências
- Sem dependência de CDN de fontes (CSP mais restrita, privacidade).
- Escala tipográfica definida nos tokens do Design System (Etapa 3).
