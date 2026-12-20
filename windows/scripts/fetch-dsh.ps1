# 准备 ShkmCode Windows 底座：官方 DeepSeek Harness（MIT UI/框架）+ 本地 Pi 桥接
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot          # windows/
$win = Split-Path -Parent $root                    # ShkmCode/
$payload = Join-Path $root 'payload'
$dshTarget = Join-Path $payload 'dsh-app'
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
New-Item -ItemType Directory -Force -Path $payload | Out-Null
if (Test-Path $dshTarget) { Remove-Item -Recurse -Force $dshTarget }
Copy-Item -Recurse -Force $installed $dshTarget
if (Test-Path (Join-Path $dshTarget 'ShkmCode.exe')) { Remove-Item -Force (Join-Path $dshTarget 'ShkmCode.exe') }

# 本地 Pi 桥接脚本
$bridgeTarget = Join-Path $payload 'bridge'
New-Item -ItemType Directory -Force -Path $bridgeTarget | Out-Null
Copy-Item -Force (Join-Path $root 'bridge\server.js') $bridgeTarget
Copy-Item -Force (Join-Path $root 'bridge\ensure-config.js') $bridgeTarget

# Pi 运行时（从本机 npm 全局安装复制）
$piSource = Join-Path $env:APPDATA 'npm\node_modules\@earendil-works\pi-coding-agent'
if (-not (Test-Path $piSource)) {
  $npmRoot = (& npm root -g 2>$null | Select-Object -First 1)
  if ($npmRoot) { $piSource = Join-Path $npmRoot '@earendil-works\pi-coding-agent' }
}
if (-not (Test-Path $piSource)) {
  throw '未找到 Pi CLI（请先 npm install -g @earendil-works/pi-coding-agent）'
}
$piTarget = Join-Path $payload 'pi-runtime\pi-coding-agent'
if (Test-Path $piTarget) { Remove-Item -Recurse -Force $piTarget }
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $piTarget) | Out-Null
Copy-Item -Recurse -Force $piSource $piTarget

# 编译 C# 启动器（启动 Pi 桥接 -> 启动 DeepSeek Harness UI，退出时清理桥接）
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path $csc)) { throw "未找到 csc.exe：$csc" }
$outExe = Join-Path $payload 'ShkmCode.exe'
$icon = Join-Path $dshTarget 'resources\tray.ico'
& $csc -nologo -target:winexe -r:System.Windows.Forms.dll "-win32icon:$icon" "-out:$outExe" (Join-Path $root 'launcher\ShkmCode.cs')
if ($LASTEXITCODE -ne 0) { throw "编译启动器失败：$LASTEXITCODE" }
Write-Host "Payload ready: $payload"
