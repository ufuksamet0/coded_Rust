param([ValidateSet('x64','ia32')][string]$Architecture)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or -not $env:RUNNER_TEMP) { throw 'Run this check only on a disposable Windows Actions runner; it creates per-user registry entries and shortcuts' }
if ((Test-Path 'HKCU:\Software\Coded') -or (Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Coded') -or (Test-Path (Join-Path ([Environment]::GetFolderPath('Programs')) 'Coded'))) { throw 'A Coded installation or shortcut already exists; refusing to alter it' }
$root = Split-Path $PSScriptRoot -Parent
$candidates = @(Get-ChildItem (Join-Path $root 'dist') -Filter "Coded-*-windows-$Architecture.json")
if ($candidates.Count -ne 1) { throw 'Expected exactly one installer manifest for the requested architecture' }
$manifestFile = $candidates[0].FullName
$manifest = Get-Content $manifestFile -Raw | ConvertFrom-Json
$installer = Join-Path (Split-Path $manifestFile) $manifest.artifact
if ((Get-FileHash $installer -Algorithm SHA256).Hash.ToLowerInvariant() -ne $manifest.artifact_sha256) { throw 'Installer hash mismatch' }
$isolated = Join-Path $env:RUNNER_TEMP "coded-install-$Architecture-$([Guid]::NewGuid().ToString('N'))"
$env:CODED_HOME = Join-Path $isolated 'home'
$install = Join-Path $isolated 'app'
New-Item -ItemType Directory -Force $env:CODED_HOME | Out-Null
$sentinel = Join-Path $env:CODED_HOME 'preserve.txt'
Set-Content $sentinel 'Existing data must survive uninstall'
$process = Start-Process $installer -ArgumentList '/S',"/D=$install" -Wait -PassThru
if ($process.ExitCode -ne 0) { throw "Installer exit $($process.ExitCode)" }
$cli = Join-Path $install 'coded.exe'
$version = & $cli --version
if ($LASTEXITCODE -ne 0 -or $version.Trim() -ne $manifest.version) { throw 'Installed CLI failed' }
$desktop = Join-Path $install 'CodedDesktop.exe'
if ((Get-FileHash $desktop -Algorithm SHA256).Hash.ToLowerInvariant() -ne $manifest.desktop_binary_sha256) { throw 'Installed desktop changed' }
if ((Get-FileHash $cli -Algorithm SHA256).Hash.ToLowerInvariant() -ne $manifest.cli_sha256) { throw 'Installed CLI changed' }
$uninstaller = Join-Path $install 'Uninstall.exe'
$removed = Start-Process $uninstaller -ArgumentList '/S' -Wait -PassThru
if ($removed.ExitCode -ne 0) { throw "Uninstaller exit $($removed.ExitCode)" }
$deadline = [DateTime]::UtcNow.AddSeconds(20)
while ((Test-Path $desktop) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 100 }
if ((Test-Path $desktop) -or (Test-Path $cli)) { throw 'Uninstall did not remove both installed executables' }
if (-not (Test-Path $sentinel)) { throw 'Uninstall removed existing application data' }
@{ architecture=$Architecture; install='PASS'; installed_cli='PASS'; desktop_hash='PASS'; uninstall='PASS'; existing_data_preserved='PASS'; native_gui='NOT_CHECKED_BY_INSTALLER_TEST' } | ConvertTo-Json | Set-Content (Join-Path $root "docs/evidence/windows-install-$Architecture.json")
