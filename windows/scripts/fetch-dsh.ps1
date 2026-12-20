# 准备官方开源 DeepSeek Harness 桌面端（MIT）作为 ShkmCode Windows 底座
# 1) 优先复制本机已安装的 DeepSeek Harness（%LOCALAPPDATA%\Programs\DeepSeek Harness）
# 2) 若未安装，则下载官方安装包并静默安装后再复制
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = Join-Path $root 'dsh-app'
$installed = Join-Path $env:LOCALAPPDATA 'Programs\DeepSeek Harness'
if (-not (Test-Path (Join-Path $installed 'DeepSeek Harness.exe'))) {
  $url = 'https://download.deepseek.com/dsh-desk/bin/win-x64/stable/deepseek-harness-0.3.0-rc.4-win-x64.exe'
  $setup = Join-Path $env:TEMP 'deepseek-harness-setup.exe'
  Write-Host "Downloading official DeepSeek Harness installer: $url"
  Invoke-WebRequest -Uri $url -OutFile $setup -UseBasicParsing
  Start-Process -FilePath $setup -ArgumentList '/S' -Wait
  if (-not (Test-Path (Join-Path $installed 'DeepSeek Harness.exe'))) {
    throw "DeepSeek Harness 安装未找到：$installed"
  }
}
if (Test-Path $target) { Remove-Item -Recurse -Force $target }
Copy-Item -Recurse -Force $installed $target
Rename-Item (Join-Path $target 'DeepSeek Harness.exe') 'ShkmCode.exe' -Force
Get-Item (Join-Path $target 'ShkmCode.exe') | Select-Object FullName, Length
