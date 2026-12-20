# 下载官方开源 MiMo-Code Windows x64 发行版（v0.1.18），解压 mimo.exe 到 windows/resources/
$ErrorActionPreference = 'Stop'
$version = 'v0.1.18'
$url = "https://github.com/XiaomiMiMo/MiMo-Code/releases/download/$version/mimocode-windows-x64.zip"
$root = Split-Path -Parent $PSScriptRoot
$res = Join-Path $root 'resources'
New-Item -ItemType Directory -Force -Path $res | Out-Null
$zip = Join-Path $env:TEMP 'mimocode-windows-x64.zip'
$tmp = Join-Path $env:TEMP 'mimocode-extract'
if (-not (Test-Path (Join-Path $res 'mimo.exe'))) {
  Write-Host "Downloading $url ..."
  Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
  Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
  Expand-Archive -Path $zip -DestinationPath $tmp -Force
  Copy-Item (Join-Path $tmp 'mimo.exe') (Join-Path $res 'mimo.exe') -Force
  Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
Copy-Item (Join-Path $res 'MIMOCODE_LICENSE') (Join-Path $res 'MIMOCODE_LICENSE') -ErrorAction SilentlyContinue
Get-Item (Join-Path $res 'mimo.exe') | Select-Object FullName, Length
