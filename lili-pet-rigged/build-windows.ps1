<#
.SYNOPSIS
    一键编译「LiliKey · 狸哩悬浮键盘」(Windows) 并打包安装包 + 绿色版 zip。

.DESCRIPTION
    需要：
      * Rust (stable, x86_64-pc-windows-msvc)  https://rustup.rs
      * Node.js 18+                            https://nodejs.org
      * WebView2 Runtime（Win10/11 一般已自带，NSIS 安装包会自动引导安装）

    产物：
      release\LiliKey_<version>_x64-setup.exe            NSIS 安装包（当前用户安装，无需管理员）
      release\LiliKey-<version>-win64-portable.zip       绿色版（lili-key.exe + README）

.EXAMPLE
    .\build-windows.ps1
    .\build-windows.ps1 -SkipInstall
#>
[CmdletBinding()]
param(
    [switch]$SkipInstall
)

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root

function Require-Cmd($name, $hint) {
    if (-not (Get-Command $name -ErrorAction SilentlyContinue)) {
        throw "找不到 $name。$hint"
    }
}

Write-Host '==> 检查工具链' -ForegroundColor Cyan
Require-Cmd cargo '请先安装 Rust: https://rustup.rs （并选择 x86_64-pc-windows-msvc）'
Require-Cmd npm   '请先安装 Node.js 18+: https://nodejs.org'

if (-not (Test-Path (Join-Path $Root 'node_modules'))) { $SkipInstall = $false }
if (-not $SkipInstall) {
    Write-Host '==> npm install (vite + @tauri-apps/cli)' -ForegroundColor Cyan
    npm install
    if ($LASTEXITCODE -ne 0) { throw 'npm install 失败' }
}

Write-Host '==> npm run build (Vite 前端)' -ForegroundColor Cyan
npm run build
if ($LASTEXITCODE -ne 0) { throw 'Vite 前端构建失败' }

Write-Host '==> npm run tauri build (release, NSIS)' -ForegroundColor Cyan
npm run tauri build
if ($LASTEXITCODE -ne 0) { throw 'tauri build 失败' }

$version = (Get-Content (Join-Path $Root 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json).version
$dist = Join-Path $Root 'release'
New-Item -ItemType Directory -Force -Path $dist | Out-Null

$exe = Join-Path $Root 'src-tauri\target\release\lili-key.exe'
if (-not (Test-Path $exe)) { throw "未找到编译产物 $exe" }

$nsisDir = Join-Path $Root 'src-tauri\target\release\bundle\nsis'
$setup = Get-ChildItem -Path $nsisDir -Filter '*setup.exe' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($setup) {
    $setupOut = Join-Path $dist "LiliKey_${version}_x64-setup.exe"
    Copy-Item $setup.FullName $setupOut -Force
    Write-Host "==> 安装包: $setupOut ($((Get-Item $setupOut).Length) bytes)" -ForegroundColor Green
} else {
    Write-Warning "没有在 $nsisDir 找到 NSIS setup.exe（检查 tauri.conf.json 的 bundle.targets）"
}

Write-Host '==> 打包绿色版 zip' -ForegroundColor Cyan
$stage = Join-Path $dist 'portable-stage'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item $exe (Join-Path $stage 'lili-key.exe')
Get-ChildItem -Path (Join-Path $Root 'src-tauri\target\release') -Filter '*.dll' -File -ErrorAction SilentlyContinue |
    ForEach-Object { Copy-Item $_.FullName (Join-Path $stage $_.Name) }
if (Test-Path (Join-Path $Root 'README.md')) { Copy-Item (Join-Path $Root 'README.md') (Join-Path $stage 'README.md') }
$zip = Join-Path $dist "LiliKey-${version}-win64-portable.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
Remove-Item $stage -Recurse -Force
Write-Host "==> 绿色版: $zip ($((Get-Item $zip).Length) bytes)" -ForegroundColor Green

Write-Host ''
Write-Host '完成 ✅' -ForegroundColor Green
Get-ChildItem $dist -File | Format-Table Name, Length, LastWriteTime -AutoSize
