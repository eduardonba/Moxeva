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
# A chave dos links de proposta precisa ser sempre a mesma. Se faltar, sorteia uma e a guarda.
if (-not $env:SHARE_LINK_KEY) {
    $bytes = New-Object byte[] 32
    $random = [Security.Cryptography.RandomNumberGenerator]::Create()
    $random.GetBytes($bytes)
    $random.Dispose()
    $env:SHARE_LINK_KEY = -join ($bytes | ForEach-Object { $_.ToString('x2') })
    # Latin-1 devolve cada byte como estava: os acentos do arquivo nao mudam.
    $latin1 = [Text.Encoding]::GetEncoding(28591)
    $path = (Resolve-Path $envFile).Path
    $text = [IO.File]::ReadAllText($path, $latin1)
    $entry = "SHARE_LINK_KEY=$env:SHARE_LINK_KEY"
    if ($text -match '(?m)^[ \t]*SHARE_LINK_KEY[ \t]*=[^\r\n]*') {
        $text = $text.Replace($Matches[0], $entry)
    } else {
        $text = $text.TrimEnd() + "`r`n" + $entry + "`r`n"
    }
    [IO.File]::WriteAllText($path, $text, $latin1)
    Write-Host "SHARE_LINK_KEY criada e guardada no .env."
}
Write-Host "Variaveis do .env carregadas nesta sessao."
