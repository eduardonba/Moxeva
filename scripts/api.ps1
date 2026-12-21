# Atalhos da API Rust. Carrega o .env e executa o comando pedido.
# Uso:  .\scripts\api.ps1 serve | migrate | test | check | openapi
param([Parameter(Mandatory = $true)][ValidateSet('serve', 'migrate', 'test', 'check', 'openapi')][string]$Command)

. (Join-Path $PSScriptRoot 'dev-env.ps1')
$manifest = Join-Path $PSScriptRoot '..\apps\api\Cargo.toml'

switch ($Command) {
    'serve'   { cargo run --manifest-path $manifest -- serve }
    'migrate' { cargo run --manifest-path $manifest -- migrate }
    'openapi' { cargo run --quiet --manifest-path $manifest -- openapi }
    'check'   {
        cargo fmt --manifest-path $manifest --check
        if ($?) { cargo clippy --manifest-path $manifest --all-targets -- -D warnings }
    }
    'test'    {
        # Os testes de integracao usam a role dona das tabelas (precisa de CREATEDB).
        $env:DATABASE_URL = $env:MIGRATION_DATABASE_URL
        cargo test --manifest-path $manifest
    }
}
