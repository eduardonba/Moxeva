# Cria as roles e o banco da aplicacao no PostgreSQL local (executar UMA vez).
# Uso:  .\scripts\db-init.ps1
# O psql pede a senha do superusuario "postgres". Ela nao e lida nem guardada por este script.
# As senhas das roles da aplicacao vem do .env (APP_OWNER_PASSWORD, APP_USER_PASSWORD, APP_ADMIN_PASSWORD).
param([string]$SuperUser = 'postgres', [string]$DbHost = 'localhost', [int]$Port = 5432)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'dev-env.ps1')

$psql = Get-Command psql -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $psql) {
    $candidate = Get-ChildItem 'C:\Program Files\PostgreSQL\*\bin\psql.exe' -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending | Select-Object -First 1
    if ($candidate) { $psql = $candidate.FullName }
}
if (-not $psql) { throw 'psql nao encontrado. Instale o PostgreSQL com "Command Line Tools".' }

$initDir = Join-Path $PSScriptRoot '..\database\init'
# Uma unica sessao do psql: a senha e pedida uma vez e reaproveitada no \connect do 01-roles.sql.
& $psql -U $SuperUser -h $DbHost -p $Port -d postgres -v ON_ERROR_STOP=1 `
    -f (Join-Path $initDir '01-roles.sql') -f (Join-Path $initDir '02-dev-only.sql')
if ($LASTEXITCODE -ne 0) { throw "Falha ao criar roles e banco (codigo $LASTEXITCODE)." }
Write-Host 'Roles e banco criados. Proximo passo: .\scripts\api.ps1 migrate'
