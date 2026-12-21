# ADR-0012 — Ambiente de desenvolvimento em WSL2

- **Status:** substituída pela [ADR-0013](0013-desenvolvimento-nativo-no-windows.md) (2026-12-20)

## Contexto
A máquina de desenvolvimento é Windows 11, sem Rust, Docker nem WSL. Bind mounts de `C:\` em containers Linux são lentos e quebram o file watching.

## Decisão
- WSL2 (Ubuntu) + Docker Desktop com backend WSL2.
- Rust (rustup), Node e pnpm instalados **dentro do WSL**; o repositório fica em `~/code/` no sistema de arquivos Linux.
- Guia: `docs/setup/ambiente-de-desenvolvimento.md`.

## Consequências
- Hot reload e compilação com desempenho nativo.
- Editor via extensão WSL do VS Code (ou equivalente).
