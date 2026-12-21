# 狸哩桌宠 · Lili Pet（Windows 桌面宠合集）

Ryne 的狸哩（Lili）原画 Windows 桌面宠，两个独立版本放在同一个仓库里，共用一套 GitHub Actions 云端构建：

| 版本 | 目录 | 一句话介绍 | 应用名 |
| --- | --- | --- | --- |
| 🧍 **原画关节版**（站姿） | [`lili-pet-rigged/`](lili-pet-rigged/) | 把 1086×1448 原画拆成 7 块关节图层，呼吸、摇尾巴、抖鳍耳，跟着你敲键盘抬手 | `LiliPet` |
| 🐱 **Bongo Cat 趴桌版** | [`lili-pet-bongo/`](lili-pet-bongo/) | 趴桌敲键盘的四帧精灵，左手键 / 右手键 / 双手键分别对应三张敲键盘表情 + 挤压回弹，带 WPM 计数胶囊 | `LiliPetBongo` |

两个版本都是 **Tauri 2** 桌面应用：透明、无边框、永远置顶、不占任务栏，左键按住即可拖动；Windows 全局低级键盘钩子（`WH_KEYBOARD_LL`，独立线程 + 消息循环，只监听、不拦截任何按键）；系统托盘菜单提供缩放、透明度、鼠标穿透、开机自启和退出。

![原画关节版预览](lili-pet-rigged/docs/preview.png)
![Bongo Cat 趴桌版预览](lili-pet-bongo/docs/preview.png)

## 两个版本怎么选

| | 🧍 原画关节版 `lili-pet-rigged` | 🐱 Bongo Cat 趴桌版 `lili-pet-bongo` |
| --- | --- | --- |
| 美术素材 | 原画零重绘拆分 7 层（尾 / 身 / 双耳 / 头 / 双臂），全画布 1086×1448 | 4 帧 640×480 透明精灵：`idle` / `left` / `right` / `both` |
| 待机动画 | 呼吸起伏、尾巴左右摆、鳍耳随机轻抖、头部微晃 | 静止趴桌，敲键时 150ms 挤压回弹 |
| 打字反应 | 左半区按键 → 左臂轻敲；右半区 → 右臂；Space / Enter → 双手抬起 + 尾巴开心摆 + 点头 | 左 / 右 / 双手三张对应表情帧即时切换 |
| 附加 UI | 脚前磨砂玻璃迷你键盘，键帽实时点亮并分区发光 | 磨砂玻璃 WPM / 按键计数胶囊（累计按键数 + 近 10 秒 WPM，可开关） |
| 窗口 | 默认 50% 缩放（543×724），可切 50/75/100/125% | 默认 100%（480×360），可切 50/75/100/125% |
| 托盘菜单 | 缩放 · 透明度 · 鼠标穿透 · 开机自启 · 退出，双击托盘把宠物提到最前 | 缩放（底部中心锚定）· 透明度 · 鼠标穿透 · 显示按键计数 · 开机自启 · 退出 |
| 应用标识 | `com.fsskystudio.lilipet` | `com.fsskystudio.lilipet.bongo` |

> 两个版本可以同时安装使用，互不冲突。各自的详细说明见 [`lili-pet-rigged/README.md`](lili-pet-rigged/README.md) 与 [`lili-pet-bongo/README.md`](lili-pet-bongo/README.md)。

## 下载 / 构建产物

推到 `main` 或手动触发 Actions 后，工作流 `.github/workflows/build-windows.yml` 会在 `windows-latest` 上并行构建两个版本，每个版本上传一个 artifact：

| Artifact | 内容 |
| --- | --- |
| `lili-pet-rigged-windows` | `LiliPet_<version>_x64-setup.exe`（NSIS 安装包，当前用户安装）+ `LiliPet-<version>-win64-portable.zip`（绿色版） |
| `lili-pet-bongo-windows` | `LiliPetBongo_<version>_x64-setup.exe`（NSIS 安装包，当前用户安装）+ `LiliPetBongo-<version>-win64-portable.zip`（绿色版） |

- 绿色版 zip 里是编译好的 `.exe`（及同目录 DLL，如有）+ 该版本的 `README.md`，解压双击即用，依赖系统自带的 WebView2 Runtime（Win10/11 一般已自带）。
- 安装包 / 绿色版均未做代码签名，首次运行可能出现 SmartScreen 提示，点「更多信息 → 仍要运行」即可。

## 仓库结构

```
lili-pet/
├─ lili-pet-rigged/            # 原画关节版（Tauri 2，前端纯静态无打包器）
│  ├─ src/                     # index.html / main.js / style.css / assets（7 张关节图层）
│  ├─ src-tauri/               # Rust：键盘钩子 / 托盘 / 窗口缩放 / 开机自启
│  └─ build-windows.ps1        # 本机一键构建
├─ lili-pet-bongo/             # Bongo Cat 趴桌版（Tauri 2 + Vite）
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
3. 在 `src-tauri/` 里跑 `cargo test`（例如 bongo 的按键分区映射单测）；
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

- 「鼠标穿透」打开后窗口对鼠标完全透明（点不到宠物也拖不动），但键盘钩子仍然生效——想边打字边看狸哩敲键盘就开它，需要拖动时从托盘把「鼠标穿透」关掉即可。
- 开机自启写入当前用户注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`（关节版值名 `LiliPet`，Bongo 版值名 `LiliPetBongo`），无需管理员权限；移动 exe 位置后重新勾选一次即可更新路径。

---

狸哩 / Lili © [fsskystudio](https://github.com/fsskystudio)
