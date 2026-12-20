# 使用 NSIS 打包单文件安装器（ShkmCode-Setup-0.6.0-x64.exe）
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$win = Split-Path -Parent $root
$payload = Join-Path $root 'payload'
if (-not (Test-Path (Join-Path $payload 'ShkmCode.exe')) -or -not (Test-Path (Join-Path $payload 'dsh-app\DeepSeek Harness.exe')) -or -not (Test-Path (Join-Path $payload 'pi-runtime\pi-coding-agent\dist\bundle\cli.js'))) {
  & (Join-Path $PSScriptRoot 'fetch-dsh.ps1')
}
$out = Join-Path $win 'dist-installer'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$makensis = Get-ChildItem "$env:LOCALAPPDATA\electron-builder\Cache" -Recurse -Filter makensis.exe -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty FullName
if (-not $makensis) {
  $cmd = Get-Command makensis.exe -ErrorAction SilentlyContinue
  if ($cmd) { $makensis = $cmd.Source }
}
if (-not $makensis) { throw '未找到 makensis.exe（请先安装 NSIS 或运行过 electron-builder）' }
Push-Location (Join-Path $root 'installer')
try {
  & $makensis 'ShkmCode.nsi'
  if ($LASTEXITCODE -ne 0) { throw "makensis 失败：$LASTEXITCODE" }
} finally { Pop-Location }
Get-Item (Join-Path $out 'ShkmCode-Setup-0.6.0-x64.exe') | Select-Object FullName, Length
