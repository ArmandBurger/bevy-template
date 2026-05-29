# Recreates the assets symlink needed for the Android build.
# Survives `configure` self-destruct so it can be re-run after a fresh clone.
#
# Windows requires Developer Mode enabled
# (Settings -> Privacy & Security -> For Developers)
# OR running PowerShell as Administrator.
$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path "$PSScriptRoot\..").Path
$Link = Join-Path $RepoRoot "platform\android\app\src\main\assets"
$Target = "..\..\..\..\..\assets"
if (Test-Path $Link) { Remove-Item -Recurse -Force $Link }
New-Item -ItemType SymbolicLink -Path $Link -Target $Target | Out-Null
Write-Host "Recreated: $Link -> $Target"
