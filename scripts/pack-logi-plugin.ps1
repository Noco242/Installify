# Baut das Logi-Options+-Plugin, packt es als .lplug4 und prüft das Paket.
# Mit -Tag hängt es die Datei zusätzlich an das Gitea-Release dieses Tags.
#
# Aufruf:  powershell -File scripts/pack-logi-plugin.ps1
#          powershell -File scripts/pack-logi-plugin.ps1 -Tag v0.3.0
#
# Voraussetzungen: .NET 10 SDK, Logi Options+ (liefert PluginApi.dll) und
# LogiPluginTool (dotnet tool install --global LogiPluginTool).
# Die CI kann das Plugin nicht bauen: PluginApi.dll gibt es nur mit Logi Options+.
param([string]$Tag)
$ErrorActionPreference = "Stop"

$root = Resolve-Path (Join-Path $PSScriptRoot "..")
$src = Join-Path $root "integrations\logi-options\src"
$yaml = Get-Content (Join-Path $src "package\metadata\LoupedeckPackage.yaml") -Raw
$version = [regex]::Match($yaml, '(?m)^version:\s*(\S+)').Groups[1].Value
$outDir = Join-Path $root "integrations\logi-options\dist"
$package = Join-Path $outDir "Installify_$version.lplug4"

$tool = Get-Command logiplugintool -ErrorAction SilentlyContinue
$tool = if ($tool) { $tool.Source } else { Join-Path $env:USERPROFILE ".dotnet\tools\logiplugintool.exe" }
if (-not (Test-Path $tool)) { throw "LogiPluginTool fehlt: dotnet tool install --global LogiPluginTool" }

dotnet build $src -c Release --nologo -v quiet
if ($LASTEXITCODE -ne 0) { throw "Build fehlgeschlagen" }
New-Item -ItemType Directory -Force $outDir | Out-Null
Remove-Item $package -ErrorAction SilentlyContinue
& $tool pack (Join-Path $root "integrations\logi-options\bin\Release\") $package
if ($LASTEXITCODE -ne 0) { throw "Packen fehlgeschlagen" }
& $tool verify $package
if ($LASTEXITCODE -ne 0) { throw "Paket ist ungültig" }
Write-Host "Paket: $package"

if (-not $Tag) { return }

# Hochladen: Token aus dem Git-Credential-Manager (derselbe wie für git push).
$remote = (git -C $root remote get-url gitea).Trim()
$uri = [Uri]$remote
$repo = $uri.AbsolutePath.Trim('/') -replace '\.git$', ''
$api = "$($uri.Scheme)://$($uri.Authority)/api/v1/repos/$repo"
$cred = "protocol=$($uri.Scheme)`nhost=$($uri.Authority)`n`n" | git credential fill
$token = ($cred | Where-Object { $_ -like 'password=*' }) -replace '^password=', ''
if (-not $token) { throw "Kein Gitea-Token im Credential-Manager" }
$headers = @{ Authorization = "token $token" }

$release = Invoke-RestMethod "$api/releases/tags/$Tag" -Headers $headers
$name = Split-Path $package -Leaf
$old = $release.assets | Where-Object { $_.name -eq $name }
if ($old) { Invoke-RestMethod "$api/releases/$($release.id)/assets/$($old.id)" -Method Delete -Headers $headers | Out-Null }
# curl.exe statt Invoke-RestMethod: Windows PowerShell 5.1 kann kein multipart/form-data.
curl.exe -fsS -X POST "$api/releases/$($release.id)/assets?name=$name" -H "Authorization: token $token" -F "attachment=@$package" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "Hochladen fehlgeschlagen" }
Write-Host "Hochgeladen zu Release $Tag`: $name"
