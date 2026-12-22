# Ambiente de desenvolvimento (Windows, nativo)

Decisão registrada na [ADR-0013](../decisions/0013-desenvolvimento-nativo-no-windows.md): desenvolvimento direto no Windows, sem WSL. O Docker é opcional e entra depois (seção 7).

Tempo estimado: 30–60 min (o Build Tools é o mais demorado).

> Coloque o projeto numa pasta de **caminho curto**, como `C:\dev\gestao`. Caminhos muito longos fazem o linker do Rust falhar com `LNK1104` (limite de 260 caracteres do Windows). Se não for possível, defina `CARGO_TARGET_DIR` no `.env` apontando para uma pasta curta.

## 1. Programas (PowerShell **como administrador**)

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--passive --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

```powershell
winget install --id PostgreSQL.PostgreSQL.18 -e --interactive
```

No instalador do PostgreSQL:

- Componentes: **PostgreSQL Server** e **Command Line Tools** (o pgAdmin é opcional; o Stack Builder não é necessário).
- Porta **5432** e locale padrão.
- Defina a senha do superusuário `postgres` e guarde-a. Ela é usada uma única vez, no passo 4, e não vai para nenhum arquivo do projeto.

```powershell
winget install --id Rustlang.Rustup -e
```

Node.js 24 ou superior (o CI e as imagens usam o 26) e o pnpm na versão do projeto:

```powershell
npm install --global pnpm@12.30.1
```

## 2. Conferir

Abra um terminal novo (para pegar o PATH atualizado):

```powershell
rustc --version
```

```powershell
node --version
```

```powershell
pnpm --version
```

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" --version
```

```powershell
Get-Service postgresql*
```

O Rust instala sozinho a versão fixada no `rust-toolchain.toml` (1.100.1) no primeiro `cargo`. O serviço do PostgreSQL deve aparecer como `Running`.

## 3. Variáveis de ambiente

Copie o exemplo e troque **todas** as senhas `troque-me-*` por valores aleatórios (elas são só do seu ambiente local):

```powershell
Copy-Item .env.example .env
```

O `.env` é ignorado pelo Git e pelo Docker. `POSTGRES_SUPERUSER_PASSWORD` só é usada pelo Docker (seção 7); no PostgreSQL instalado, a senha do `postgres` fica só com você.

## 4. Banco de dados (uma vez)

Os scripts `.ps1` do projeto são executados com `-ExecutionPolicy Bypass`, que vale só para aquele processo e não altera a política do Windows:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\db-init.ps1
```

O `psql` pede a senha do `postgres`. O script cria as roles `app_owner`, `app_user` e `app_admin` e o banco `app` (ADR-0008).

Depois, aplique as migrations:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 migrate
```

## 5. Rodar

API (porta 8080):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 serve
```

Frontend (porta 5173), em outro terminal:

```powershell
pnpm install
```

```powershell
pnpm web:dev
```

Abra `http://localhost:5173`: a página mostra "API: disponível" quando a API e o banco estão no ar. A documentação da API fica em `http://127.0.0.1:8080/docs` (só em desenvolvimento).

## 6. Verificações (as mesmas do CI)

| O quê | Comando |
|---|---|
| API: formatação e Clippy | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 check` |
| API: testes (incluem banco) | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 test` |
| Atualizar o contrato OpenAPI | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\api.ps1 openapi > docs\api\openapi.json` (veja a nota abaixo) |
| Regenerar os tipos TypeScript | `pnpm api:types` |
| Web: tipos | `pnpm web:check` |
| Web: lint e formatação | `pnpm web:lint` |
| Web: testes unitários | `pnpm --filter web exec vitest --run --project server` |
| Web: testes de componente e E2E | `pnpm --filter web test` (baixa o Chromium do Playwright na primeira vez: cerca de 456 MB, entre o Chrome for Testing e o headless shell) |
| Web: tamanho do JavaScript inicial | `pnpm --filter web run build` e depois `pnpm --filter web run bundle:report` |

**Catálogo de componentes.** Em `pnpm web:dev`, todos os componentes aparecem em `http://localhost:5173/dev/ui`, com os dois temas. Fora do modo dev a página só existe com `UI_CATALOG=enabled`, usada pelos testes E2E contra o build de produção; nunca defina essa variável em produção.

> No Windows PowerShell 5.1, o `>` grava em UTF-16. Para atualizar o `openapi.json`, prefira o Git Bash: `cargo run --quiet --manifest-path apps/api/Cargo.toml -- openapi > docs/api/openapi.json`. O CI recusa o arquivo se ele estiver diferente do gerado.

## 7. Docker (opcional, depois)

Instale o Docker Desktop (`winget install --id Docker.DockerDesktop -e`), defina `POSTGRES_SUPERUSER_PASSWORD` no `.env` e rode na raiz:

```powershell
docker compose up --build
```

Sobem o banco (na porta 5433, para não conflitar com o PostgreSQL local), as migrations, a API (só na rede interna) e o web em `http://localhost:3000`. Outros comandos:

| O quê | Comando |
|---|---|
| Parar | `docker compose down` |
| Parar e apagar o banco | `docker compose down -v` |
| Logs | `docker compose logs -f api` |
| Rodar migrations de novo | `docker compose run --rm migrate` |

> Os arquivos Docker foram escritos mas **ainda não foram verificados** numa máquina com Docker. A primeira execução faz parte da checklist de segurança da fundação.
