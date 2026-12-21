#requires -Version 5.1
<#
.SYNOPSIS
  在 Windows 上一键构建「狸哩 Bongo Cat 趴桌版桌宠」。

.DESCRIPTION
  1. 检查 Node.js / Rust 工具链
  2. npm install
  3. npm run tauri build（产出 NSIS 安装包 setup.exe）
  4. 额外打包一个免安装绿色版 zip（portable\LiliPetBongo）

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\build-windows.ps1
#>
param(
  [switch]$SkipInstall
)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

function Find-Cargo {
  if (Get-Command cargo -ErrorAction SilentlyContinue) { return }
  $cargoDir = Join-Path $env:USERPROFILE ".cargo\bin"
  if (Test-Path (Join-Path $cargoDir "cargo.exe")) {
    $env:Path = "$cargoDir;$env:Path"
    return
  }
  throw "未找到 Rust 工具链，请先安装: https://rustup.rs/ （安装后重开终端）"
}

if (-not (Get-Command node -ErrorAction SilentlyContinue) -or -not (Get-Command npm -ErrorAction SilentlyContinue)) {
  throw "未找到 Node.js，请先安装 Node.js 20+： https://nodejs.org/"
}
Find-Cargo

if (-not $SkipInstall) {
  Write-Host "==> npm install" -ForegroundColor Cyan
  npm install --no-audit --no-fund
  if ($LASTEXITCODE -ne 0) { throw "npm install 失败" }
}

Write-Host "==> npm run tauri build" -ForegroundColor Cyan
npm run tauri build
if ($LASTEXITCODE -ne 0) { throw "tauri build 失败" }

# ---- 收集产物并打绿色版 zip ----
$release = Join-Path $PSScriptRoot "src-tauri\target\release"
$exe = Get-ChildItem -Path $release -Filter "*.exe" -File |
  Where-Object { $_.Name -notmatch "build-script|build_script" } |
  Select-Object -First 1
if (-not $exe) { throw "没有在 $release 找到编译好的 exe" }

$portableDir = Join-Path $PSScriptRoot "portable\LiliPetBongo"
New-Item -ItemType Directory -Force -Path $portableDir | Out-Null
Copy-Item $exe.FullName (Join-Path $portableDir $exe.Name) -Force
Copy-Item (Join-Path $PSScriptRoot "README.md") (Join-Path $portableDir "README.md") -Force

$zip = Join-Path $PSScriptRoot "lili-pet-bongo-portable-windows-x64.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $portableDir "*") -DestinationPath $zip -Force

Write-Host ""
Write-Host "构建完成 ^_^" -ForegroundColor Green
$nsisDir = Join-Path $PSScriptRoot "src-tauri\target\release\bundle\nsis"
Get-ChildItem $nsisDir -Filter *.exe -ErrorAction SilentlyContinue | ForEach-Object {
  Write-Host ("  安装包 : " + $_.FullName + "  (" + [math]::Round($_.Length / 1MB, 1) + " MB)")
}
Write-Host ("  绿色版 : " + $zip + "  (" + [math]::Round((Get-Item $zip).Length / 1MB, 1) + " MB)")
