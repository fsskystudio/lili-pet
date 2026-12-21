# 狸哩桌面合集 · LiliKey & Lili Pet（Windows）

Ryne 的狸哩（Lili）Windows 桌面应用，两个独立版本放在同一个仓库里，共用一套 GitHub Actions 云端构建：

| 版本 | 目录 | 一句话介绍 | 应用名 |
| --- | --- | --- | --- |
| ⌨️ **LiliKey 磨砂玻璃悬浮键盘** | [`lili-pet-rigged/`](lili-pet-rigged/) | 机械键盘为主角的桌面叠加层：75% / 60% / 游戏三种布局，实时按键 / 鼠标高亮 + 机械轴音效，狸哩立绘 / 趴桌皮肤，可穿透锁定打游戏不误触 | `LiliKey` |
| 🐱 **Bongo Cat 趴桌版桌宠** | [`lili-pet-bongo/`](lili-pet-bongo/) | 趴桌敲键盘的四帧精灵，左手键 / 右手键 / 双手键分别对应三张敲键盘表情 + 挤压回弹，带 WPM 计数胶囊 | `LiliPetBongo` |

两个版本都是 **Tauri 2** 桌面应用：透明、无边框、永远置顶、不占任务栏，可按住拖动；Windows 全局低级钩子（`WH_KEYBOARD_LL`，独立线程 + 消息循环，只监听、不拦截任何按键）；系统托盘菜单提供显示/隐藏、穿透锁定（`Ctrl+Alt+L` 解锁）、置顶、开机自启和退出。

## 下载 / 构建产物

推到 `main` 或手动触发 Actions 后，工作流 `.github/workflows/build-windows.yml` 会在 `windows-latest` 上并行构建两个版本，每个版本上传一个 artifact：

| Artifact | 内容 |
| --- | --- |
| `lili-pet-rigged-windows` | `LiliKey_1.0.0_x64-setup.exe`（NSIS 安装包，当前用户安装）+ `LiliKey-1.0.0-win64-portable.zip`（绿色版，内含 `lili-key.exe` + README） |
| `lili-pet-bongo-windows` | `LiliPetBongo_<version>_x64-setup.exe`（NSIS 安装包，当前用户安装）+ `LiliPetBongo-<version>-win64-portable.zip`（绿色版） |

- 绿色版 zip 里是编译好的 `.exe`（及同目录 DLL，如有）+ 该版本的 `README.md`，解压双击即用，依赖系统自带的 WebView2 Runtime（Win10/11 一般已自带）。
- 安装包 / 绿色版均未做代码签名，首次运行可能出现 SmartScreen 提示，点「更多信息 → 仍要运行」即可。

## 仓库结构

```
lili-pet/
├─ lili-pet-rigged/            # LiliKey 悬浮键盘（Tauri 2 + Vite）
│  ├─ index.html / src/        # 前端：布局 / 实时高亮 / Web Audio 合成器 / 磨砂玻璃 UI
│  ├─ src-tauri/               # Rust：键盘+鼠标钩子 / 托盘 / 窗口缩放 / 开机自启
│  ├─ tools/                   # 素材与图标生成脚本
│  └─ build-windows.ps1        # 本机一键构建
├─ lili-pet-bongo/             # Bongo Cat 趴桌版桌宠（Tauri 2 + Vite）
│  ├─ src/                     # main.js / style.css / assets（4 帧精灵）
│  ├─ src-tauri/               # Rust：keyboard_hook / keymap / autostart / 托盘
│  ├─ tools/                   # 精灵与图标生成脚本
│  └─ build-windows.ps1        # 本机一键构建
├─ .github/
│  ├─ actions/build-pet/action.yml   # 复合 Action：Node 20 + Rust stable + cargo test + tauri build + 收集产物
│  └─ workflows/build-windows.yml    # matrix（两个版本，fail-fast: false）
└─ README.md
```

## 云端构建做了什么

`.github/workflows/build-windows.yml` 用 `matrix.pet: [lili-pet-rigged, lili-pet-bongo]` 调用 `.github/actions/build-pet/action.yml`（输入 `subdir`），每个矩阵任务依次：

1. 安装 Node.js 20、Rust stable（`x86_64-pc-windows-msvc`），并用 `Swatinem/rust-cache` 缓存各自 `src-tauri` 的 Cargo 产物；
2. 在子目录里 `npm install --no-audit --no-fund`（含 Vite 的项目会先 `npm run build` 生成 `dist/`）；
3. 在 `src-tauri/` 里跑 `cargo test`（LiliKey 的 VK→键码映射单测、bongo 的按键分区映射单测）；
4. `npm run tauri build` 产出 release exe 与 NSIS 安装包；
5. 把 `*-setup.exe` 和打包了 exe + DLL + README 的绿色版 zip 收进 `out/<subdir>/`，再由 `actions/upload-artifact@v4` 上传。

## 本机构建（Windows）

前置：Node.js 18+、Rust stable（MSVC 工具链）、WebView2 Runtime；NSIS 安装包由 Tauri CLI 自动下载打包工具。

```powershell
cd lili-pet-rigged      # 或 cd lili-pet-bongo
.\build-windows.ps1
# 或用 Tauri CLI：
npm install
npm run tauri build
```

## 小贴士

- LiliKey 的「穿透锁定」打开后窗口对鼠标完全透明（点不到也拖不动，打字高亮照常），按 `Ctrl+Alt+L` 或从托盘菜单即可解锁。
- 开机自启写入当前用户注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`（LiliKey 值名 `LiliKey`，Bongo 版值名 `LiliPetBongo`），无需管理员权限；移动 exe 位置后重新勾选一次即可更新路径。

---

狸哩 / Lili © [fsskystudio](https://github.com/fsskystudio)
