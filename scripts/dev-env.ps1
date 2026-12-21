# Carrega as variaveis do arquivo .env da raiz na sessao atual do PowerShell.
# Uso:  . .\scripts\dev-env.ps1      (com o ponto na frente, para valer na sessao)
$envFile = Join-Path $PSScriptRoot '..\.env'
if (-not (Test-Path $envFile)) {
    Write-Error "Arquivo .env nao encontrado. Copie .env.example para .env e preencha."
    return
}
foreach ($line in Get-Content $envFile) {
    $trimmed = $line.Trim()
    if ($trimmed -eq '' -or $trimmed.StartsWith('#')) { continue }
    $separator = $trimmed.IndexOf('=')
    if ($separator -lt 1) { continue }
    $name = $trimmed.Substring(0, $separator).Trim()
    $value = $trimmed.Substring($separator + 1).Trim().Trim('"')
    [Environment]::SetEnvironmentVariable($name, $value, 'Process')
}
Write-Host "Variaveis do .env carregadas nesta sessao."
