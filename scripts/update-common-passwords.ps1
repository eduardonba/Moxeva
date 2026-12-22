# Atualiza a lista de senhas comuns embutida na API (apps/api/src/modules/auth/common_passwords.txt).
# Fonte: SecLists (licenca MIT), num commit fixo. Baixa 8,6 MB e guarda so as 10.000 mais usadas
# com 12 ou mais caracteres, em minusculas e sem repeticao.
$ErrorActionPreference = 'Stop'
$commit = 'c205c36a445bff37f8e58a9ec829105cd4975c58'
$url = "https://raw.githubusercontent.com/danielmiessler/SecLists/$commit/Passwords/Common-Credentials/xato-net-10-million-passwords-1000000.txt"
$target = Join-Path $PSScriptRoot '..\apps\api\src\modules\auth\common_passwords.txt'
$download = [IO.Path]::GetTempFileName()
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    (New-Object Net.WebClient).DownloadFile($url, $download)
    $seen = New-Object 'System.Collections.Generic.HashSet[string]'
    $list = New-Object 'System.Collections.Generic.List[string]'
    foreach ($line in [IO.File]::ReadLines($download)) {
        $entry = $line.Trim().ToLowerInvariant()
        if ((New-Object Globalization.StringInfo $entry).LengthInTextElements -lt 12) { continue }
        if ($seen.Add($entry)) { $list.Add($entry) }
        if ($list.Count -eq 10000) { break }
    }
    if ($list.Count -lt 3000) { throw "Lista curta demais: $($list.Count) senhas." }
    $utf8 = New-Object Text.UTF8Encoding $false
    [IO.File]::WriteAllText([IO.Path]::GetFullPath($target), (($list -join "`n") + "`n"), $utf8)
    "$($list.Count) senhas gravadas"
}
finally { Remove-Item $download -ErrorAction SilentlyContinue }
