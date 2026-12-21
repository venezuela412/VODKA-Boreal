# Runs only on a fresh Windows CI worker, with the original ZIP and a pinned installer.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:TEST_MACHINE -ne 'github-hosted') {
    throw 'Use an isolated GitHub-hosted Windows runner.'
}
$root = Join-Path $env:LOCALAPPDATA 'VODKA Boreal'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VODKA Boreal'
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'VODKA Boreal.lnk'
$menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'VODKA Boreal\VODKA Boreal.lnk'
foreach ($path in @($root, $key, $desktop, $menu, 'HKCU:\Software\VODKA Boreal')) {
    if (Test-Path -LiteralPath $path) { throw "Pre-existing installation at $path" }
}
$setup = (Resolve-Path .\VODKA-Boreal-Setup.exe).Path
function Invoke-SetupCheck([string]$File, [string]$Arguments = '/S') {
    $process = Start-Process -FilePath $File -ArgumentList $Arguments -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "Installation test returned $($process.ExitCode)" }
}

$conflict = Join-Path $env:RUNNER_TEMP 'Other VODKA'
New-Item $conflict -ItemType Directory | Out-Null
$existing = Join-Path $conflict 'vodka.exe'
Set-Content -LiteralPath $existing -Value 'existing' -NoNewline
$blocked = Start-Process -FilePath $setup -ArgumentList "/S /D=$conflict" -Wait -PassThru
if ($blocked.ExitCode -eq 0 -or (Get-Content $existing -Raw) -ne 'existing') { throw 'Existing installation was not protected' }
Write-Host 'Preserved the unrelated installation.'

Invoke-SetupCheck $setup
$installed = Get-ItemProperty -LiteralPath $key
if ($installed.DisplayVersion -ne '1.0.0-pre.1' -or $installed.InstallLocation -ne $root) { throw 'Incorrect installation metadata' }
$shell = New-Object -ComObject WScript.Shell
foreach ($shortcut in @($desktop, $menu)) {
    if (!(Test-Path $shortcut) -or $shell.CreateShortcut($shortcut).TargetPath -ne "$root\vodka-launcher.exe") { throw "Invalid shortcut $shortcut" }
}
$ref = Join-Path $env:RUNNER_TEMP 'reference'
Expand-Archive -LiteralPath .\VODKA-Boreal-Win64.zip -DestinationPath $ref
$ref = Join-Path $ref 'VODKA-Boreal'
$files = @(Get-ChildItem -LiteralPath $ref -File -Recurse)
if ($files.Count -ne 29) { throw 'Unexpected reference file count' }
foreach ($file in $files) {
    $path = Join-Path $root ([IO.Path]::GetRelativePath($ref, $file.FullName))
    if ((Get-FileHash $file.FullName).Hash -ne (Get-FileHash $path).Hash) { throw "Different file $path" }
}
Write-Host 'All 29 installed files match the portable release. Desktop and Start Menu verified.'
$marker = Join-Path $root 'keep-user-data.txt'
Set-Content -LiteralPath $marker -Value 'keep' -NoNewline
Invoke-SetupCheck $setup
if ((Get-Content $marker -Raw) -ne 'keep') { throw 'Data lost during reinstall' }
Invoke-SetupCheck (Join-Path $root 'Uninstall.exe')
foreach ($path in @($key, $desktop, $menu, 'HKCU:\Software\VODKA Boreal')) {
    if (Test-Path -LiteralPath $path) { throw "Uninstall did not remove $path" }
}
if ((Get-Content $marker -Raw) -ne 'keep' -or @(Get-ChildItem -LiteralPath $root -File -Recurse).Count -ne 1) {
    throw 'Uninstall left unexpected files or removed the test user file'
}
Write-Host 'Reinstall and uninstall passed. The test user file is intact.'
