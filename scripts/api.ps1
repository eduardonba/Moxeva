# Atalhos da API Rust. Carrega o .env e executa o comando pedido.
# Uso:  .\scripts\api.ps1 serve | migrate | seed-demo | admin | test | check | openapi | prepare
param(
    [Parameter(Mandatory = $true)][ValidateSet('serve', 'migrate', 'seed-demo', 'admin', 'test', 'check', 'openapi', 'prepare')][string]$Command,
    # Repassado ao comando. Ex.: .\scripts\api.ps1 test login::
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$Rest
)

. (Join-Path $PSScriptRoot 'dev-env.ps1')
$manifest = Join-Path $PSScriptRoot '..\apps\api\Cargo.toml'

switch ($Command) {
    'serve'   { cargo run --manifest-path $manifest -- serve }
    'migrate' { cargo run --manifest-path $manifest -- migrate }
    # Conta com uma empresa vazia. A senha aparece uma vez, no terminal.
    'seed-demo' { cargo run --manifest-path $manifest -- seed-demo }
    # Quem administra o Moxeva. Ex.: .\scripts\api.ps1 admin grant pessoa@exemplo.com
    'admin'   { cargo run --quiet --manifest-path $manifest -- admin @Rest }
    'openapi' { cargo run --quiet --manifest-path $manifest -- openapi }
    'check'   {
        cargo fmt --all --manifest-path $manifest --check
        if ($?) { cargo clippy --manifest-path $manifest --workspace --all-targets -- -D warnings }
    }
    'prepare' {
        # Atualiza apps/api/.sqlx, os metadados que as macros do SQLx usam para compilar sem banco.
        # Precisa das migrations aplicadas no banco de desenvolvimento (rode migrate antes).
        $api = Split-Path $manifest
        $cache = Join-Path (Resolve-Path $api) '.sqlx'
        New-Item -ItemType Directory -Force $cache | Out-Null
        # O prefixo \\?\ aceita caminhos com mais de 260 caracteres, que o Remove-Item recusa.
        [IO.Directory]::GetFiles("\\?\$cache", 'query-*.json') | ForEach-Object { [IO.File]::Delete($_) }
        $env:DATABASE_URL = $env:MIGRATION_DATABASE_URL
        $env:SQLX_OFFLINE = 'false'
        $env:SQLX_OFFLINE_DIR = $cache
        # O cargo nao recompila so porque uma variavel mudou.
        (Get-Item (Join-Path $api 'src\lib.rs')).LastWriteTime = Get-Date
        cargo check --manifest-path $manifest
    }
    'test'    {
        # Os testes de integracao usam a role dona das tabelas (precisa de CREATEDB).
        $env:DATABASE_URL = $env:MIGRATION_DATABASE_URL
        cargo test --manifest-path $manifest --workspace @Rest
    }
}
# Sem isto o script terminaria com sucesso mesmo quando o cargo falha.
exit $LASTEXITCODE
