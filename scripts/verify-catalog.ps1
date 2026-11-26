# Prüft, ob alle Paket-IDs aus src/lib/catalog.ts in winget existieren.
# Aufruf: powershell -File scripts/verify-catalog.ps1
$catalog = Get-Content (Join-Path $PSScriptRoot "..\src\lib\catalog.ts") -Raw
$ids = [regex]::Matches($catalog, 'app\("([^"]+)"') | ForEach-Object { $_.Groups[1].Value }
$missing = @()
foreach ($id in $ids) {
    winget show --id $id --exact --source winget --disable-interactivity --accept-source-agreements *> $null
    if ($LASTEXITCODE -ne 0) { $missing += $id; Write-Host "FEHLT: $id" -ForegroundColor Red }
    else { Write-Host "ok:    $id" }
}
Write-Host "$($ids.Count) geprüft, $($missing.Count) fehlen."
if ($missing.Count -gt 0) { exit 1 }
