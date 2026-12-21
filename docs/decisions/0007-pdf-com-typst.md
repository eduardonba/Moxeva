# ADR-0007 — Geração de PDF com Typst embutido

- **Status:** aceita (2026-12-20)

## Contexto
Alternativas: Typst como biblioteca Rust; Chromium headless (Gotenberg, um serviço pesado a mais, com risco de SSRF ao renderizar HTML); `printpdf` (baixo nível, layout manual).

## Decisão
Usar a crate `typst` dentro da API, com templates versionados, fontes embutidas e um resolvedor de arquivos sem acesso à rede nem ao sistema de arquivos.

## Consequências
- (+) Sem processo externo, sem rede, tipografia de qualidade.
- (−) Aumenta o tempo de compilação e o tamanho do binário; a API do Typst muda entre versões.
- Mitigação: crate separado no workspace, versão exata, testes de snapshot dos PDFs, geração com semáforo e timeout.
