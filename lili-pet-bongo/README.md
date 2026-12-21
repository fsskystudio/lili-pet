# 狸哩桌宠 · Bongo Cat 趴桌版（Windows）

> 敲键盘时，趴在桌边跟你一起敲键盘的狸哩 🐋⌨️

基于 Tauri 2 的 Windows 透明桌宠：无边框、永远置顶、不占任务栏。全局键盘钩子监听每一次按键，狸哩根据你按的是左手键 / 右手键 / 双手键切换四张趴桌敲键盘的表情帧，并配上一小下 Q 弹的挤压回弹；桌边还有一枚磨砂玻璃质感的迷你 WPM / 按键计数胶囊。

![preview](docs/preview.png)

## 功能特性

- **Bongo Cat 趴桌敲键盘**：四帧预加载精灵（`idle` / `left` / `right` / `both`），同画布对齐、纯透明背景，切换零闪烁。
- **敲击反馈**：每次按下按键都有 150ms 挤压回弹（squash & stretch）。
- **全局键盘钩子（Windows）**：`SetWindowsHookExW(WH_KEYBOARD_LL)` 跑在独立线程 + 消息循环里，只监听、绝不拦截按键；自动忽略 `SendInput` 等注入事件。
- **磨砂玻璃按键计数胶囊**：显示本次运行累计按键数与最近 10 秒滚动 WPM，可在托盘菜单开关。
- **透明无边框窗口**：`decorations: false`、`transparent: true`、`always_on_top: true`、`skip_taskbar: true`、`shadow: false`。
- **左键拖动**：按住桌面宠任意位置即可拖动窗口（原生 `startDragging()`）。
- **系统托盘菜单**
  - 缩放：`50%` / `75%` / `100%` / `125%`（以底部中心为锚点缩放，不跑位）
  - 透明度：`100%` / `85%` / `70%`
  - 鼠标穿透（开启后点击直接穿到下面的窗口，在托盘里再次点击即可关闭）
  - 显示按键计数（开 / 关）
  - 开机自启（写入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，无需管理员权限）
  - 退出
- **狸哩头像图标**：`src-tauri/icons/icon.ico` 为多尺寸 ICO（16/24/32/48/64/128/256），同时提供 `icon.png` 与各尺寸 PNG。

## 按键 → 左右手映射

| 手 | 按键 |
| --- | --- |
| 左手 `left` | `1-5`、`Q W E R T`、`A S D F G`、`Z X C V B`、`Tab`（半）、`CapsLock`、`~`、左 Shift/Ctrl/Alt |
| 右手 `right` | `6-9 0`、`Y U I O P`、`H J K L`、`N M`、`- = [ ] \ ; ' , . /`、右 Shift/Ctrl/Alt |
| 双手 `both` | `Space`、`Enter`、`Backspace`、`Esc`、方向键、`F1-F24`、小键盘、媒体键等其它按键，或左右手同时按住 |

## 目录结构

```
lili-pet-bongo/
├── .github/workflows/build-windows.yml   # CI：windows-latest 构建 NSIS 安装包 + 绿色版 zip
├── build-windows.ps1                     # 本地一键构建脚本
├── docs/preview.png                      # 四帧素材 2×2 预览图（深色/棋盘格底）
├── index.html                            # 桌宠页面
├── package.json
├── vite.config.js
├── src/
│   ├── main.js                           # 四帧切换、回弹、WPM 计数、拖动、托盘事件监听
│   ├── style.css                         # 透明窗口、挤压回弹动画、磨砂玻璃胶囊
│   └── assets/
│       ├── idle.png                      # 640×480 透明帧：双手搭在键盘旁
│       ├── left.png                      # 左手敲键盘（认真脸）
│       ├── right.png                     # 右手敲键盘（认真脸）
│       └── both.png                      # 双手猛敲（开心脸）
└── src-tauri/
    ├── Cargo.toml
    ├── build.rs
    ├── tauri.conf.json                   # 透明/无边框/置顶/跳过任务栏窗口配置
    ├── capabilities/default.json         # 窗口权限（拖动）
    ├── icons/                            # 狸哩头像图标（icon.ico / icon.png / 多尺寸 PNG）
    └── src/
        ├── main.rs
        ├── lib.rs                        # 托盘菜单、事件、窗口缩放/穿透
        ├── keyboard_hook.rs              # WH_KEYBOARD_LL 全局键盘钩子
        └── autostart.rs                  # 开机自启（HKCU Run 注册表项）
```

## 本地开发

前置：Node.js 20+、Rust stable（MSVC 工具链）、WebView2 Runtime（Win10 1809+ / Win11 一般自带）。

```powershell
npm install
npm run tauri dev     # 开发模式（热更新）
```

> 只用 `npm run dev` 在浏览器里打开时，页面会自动退回用 DOM 键盘事件模拟敲击，方便预览四帧效果（用 `http://localhost:1420` 访问）。

## 构建 Windows 安装包

本地一键构建（PowerShell）：

```powershell
powershell -ExecutionPolicy Bypass -File .\build-windows.ps1
```

产物：

- NSIS 安装包：`src-tauri/target/release/bundle/nsis/LiliPetBongo_1.0.0_x64-setup.exe`
- 绿色版：`lili-pet-bongo-portable-windows-x64.zip`（单个 exe，双击即用）

或直接推到 GitHub 用 Actions（`.github/workflows/build-windows.yml`）：

- 手动 `workflow_dispatch` 或 push 到 `main` 触发
- 上传两个 Artifact：`lili-pet-bongo-setup`（setup.exe）与 `lili-pet-bongo-portable`（绿色版 zip）
- 推 tag（如 `v1.0.0`）时自动把两者挂到 GitHub Release

## 使用说明

1. 运行 `LiliPetBongo.exe`（或安装包安装后从开始菜单启动），狸哩会出现在屏幕中上方，托盘出现狸哩头像图标。
2. 按住她身上的任意位置拖动，可以放到屏幕任意角落。
3. 打开托盘菜单 →「鼠标穿透」后，狸哩不再挡住鼠标点击；要关掉就再点一次托盘菜单里的「鼠标穿透」。
4. 托盘菜单 →「退出」结束程序。

## 注意事项

- 安装包 / 绿色版 exe 未做代码签名，首次运行可能出现 SmartScreen 提示，点「更多信息 → 仍要运行」即可。
- 绿色版依赖系统自带的 WebView2 Runtime；极少数精简系统如没有，装一下 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) 即可。
- 开机自启写入的是当前用户注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `LiliPetBongo` 值；移动 exe 位置后重新勾选一次即可更新路径。

## 素材说明

四帧精灵由狸哩原画（`attachments/2026-12-21/34083-…jpg`）生成并抠除纯白背景：
先用 `images --edit` 产出 `work/bongo_raw_{idle,left,right,both}.png`，再用 `tools/make_sprites.py` 做边界洪水填充 + 2px 柔和羽化 + 白底去色溢，统一缩放到 640×480 画布（等比高度 480、底部对齐、水平居中）。`tools/make_icons.py` 从狸哩脸部裁出应用图标。

---

狸哩 / Lili © fsskystudio
