# LiliKey · 狸哩磨砂玻璃悬浮键盘（Windows）

> 机械键盘是主角，狸哩是灵魂 ⌨️🐋

LiliKey 是一个基于 **Tauri 2** 的 Windows 桌面悬浮键盘叠加层：透明无边框、永远置顶、可拖动、可一键穿透锁定（打游戏不误触）。全局低级键盘 / 鼠标钩子实时点亮键帽并合成机械轴音效，内置 75% / 60% / 游戏三种布局与三套磨砂玻璃皮肤。

## 功能特性

- **三种布局**（悬停顶部细控制条切换）
  - **75% 完整键盘**（默认）：Esc + F1–F12 + Del、数字行 + Backspace、QWERTY + Tab / Enter / Shift、空格 + 修饰键 + 方向键
  - **60% 精简键盘**：经典 61 键紧凑布局
  - **游戏模式（FPS / Valorant）**：左侧左手键区（Esc、1–5、Tab、Q W E R、Shift、A S D F G、Ctrl、Alt、Space）+ 右侧**磨砂鼠标面板**，实时点亮 LMB / RMB / 滚轮 / Side 4 / Side 5
- **狸哩视觉皮肤**
  - 深色磨砂玻璃机身（`backdrop-filter: blur(24px)`、1px 玻璃描边、顶部高光、敲击时机身泛起狸色柔光）
  - 三套皮肤：**狸哩立绘**（`lili-full.png` 全身立绘）、**趴桌狸哩**（`lili-bongo-idle.png`）、**纯磨砂极简**
  - 五款「狸色」：狸紫 `#9b72ff`（默认）、瞳紫、鳍蓝、珊瑚、薄荷
  - 透明度 30%–100%、尺寸 60%–140%（以底部中心为锚点缩放）
- **实时按键动画**
  - 按下立刻亮起：狸色发光、键帽 2px 物理下压、柔和涟漪扩散
  - 双击/长按自动去重（按住不重复计数），漏掉抬键 6.5 秒自动复位
- **Web Audio 机械轴音效合成器**（零外部 MP3、零延迟）
  - `静音` / `麻将音 (Thock)` / `青轴 (Clicky)` / `茶轴 (Tactile)` + 音量滑块，支持按下 / 抬起两种音色
- **KPS / 按键计数**：顶部细控制条的实时 KPS + 累计按键徽章（可在设置面板隐藏）
- **系统托盘**（狸哩头像图标）
  - 显示 / 隐藏悬浮键盘（左键双击托盘图标同样切换）
  - **穿透锁定（游戏不误触）**——锁定后鼠标点击完全穿透到下面的游戏 / 窗口；按 `Ctrl+Alt+L` 或托盘菜单解锁
  - 窗口置顶
  - 开机自启（`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，值名 `LiliKey`，无需管理员）
  - 退出 LiliKey
- **窗口**：透明、无边框、置顶、不占任务栏、默认 `820×320`（可缩放 / 可手动拉伸自适应），首次启动居中停在任务栏上方；按住顶部细控制条或键盘背景即可拖动

## 快捷键与交互

| 操作 | 效果 |
| --- | --- |
| 鼠标移到窗口上 | 顶部细控制条滑出（布局切换 / 音效 / 按键统计 / 穿透锁定 / 置顶 / 设置） |
| 点击齿轮 | 打开磨砂设置面板（皮肤 / 狸色 / 透明度 / 尺寸 / 音效 / 音量 / 四个开关） |
| 按住顶部细条或机身背景拖动 | 移动窗口（任意位置可拖） |
| `Ctrl+Alt+L` | 解锁穿透锁定（全局生效，穿透时也能用） |

设置（布局、皮肤、狸色、透明度、尺寸、音效、音量、是否显示按键统计）自动保存在本地 `localStorage`。

## 目录结构

```
lili-pet-rigged/                     # 仓库里的矩阵目录名保持不变，产物为 LiliKey
├── index.html                       # 页面骨架（顶栏 / 键盘 / 鼠标面板 / 设置弹层）
├── package.json                     # Vite + @tauri-apps/cli
├── vite.config.js                   # 固定 1420 端口，构建到 dist/
├── build-windows.ps1                # Windows 本地一键构建
├── src/
│   ├── main.js                      # 布局 / 实时高亮 / Web Audio 合成器 / 设置 / Tauri 桥
│   ├── style.css                    # 磨砂玻璃、狸色变量、键帽下压与涟漪、游戏鼠标面板
│   └── assets/
│       ├── lili-full.png            # 全身立绘（由 parts/ 7 层合成，tools/gen_assets.py）
│       ├── lili-bongo-idle.png      # 趴桌狸哩（来自 bongo 版）
│       └── parts/                   # 1086×1448 原画关节图层（生成素材用）
├── tools/gen_assets.py              # 生成 lili-full.png 与 LiliKey 图标
└── src-tauri/
    ├── Cargo.toml                   # package = "lili-key"，产物 lili-key.exe
    ├── tauri.conf.json              # productName = LiliKey, identifier = com.fsskystudio.lilikey
    ├── capabilities/default.json    # 窗口拖动权限
    ├── icons/                       # 狸哩头像 + 键帽条图标（icon.ico 7 尺寸 / 多尺寸 PNG）
    └── src/
        ├── main.rs
        ├── lib.rs                   # 托盘菜单、窗口缩放/定位、5 个 Tauri 命令、状态事件
        ├── keymap.rs                # VK → DOM key code 映射 + 单元测试
        ├── input_hook.rs            # WH_KEYBOARD_LL + WH_MOUSE_LL + Ctrl+Alt+L 解锁
        └── autostart.rs             # 开机自启（HKCU Run 注册表项）
```

## Tauri 命令（Rust ↔ 前端）

| 命令 | 参数 | 返回 | 说明 |
| --- | --- | --- | --- |
| `get_app_state` | — | `{ clickThroughLocked, alwaysOnTop, autostart, scale }` | 当前状态快照 |
| `set_ignore_cursor_events` | `{ ignore: bool }` | 状态快照 | 穿透锁定开关（同时更新托盘勾选并广播 `app-state`） |
| `set_always_on_top` | `{ top: bool }` | 状态快照 | 置顶开关 |
| `toggle_autostart` | — | 状态快照 | 切换开机自启并回读注册表真实状态 |
| `set_window_scale` | `{ scale: 0.6–1.4 }` | 生效后的 scale | 按底部中心锚点缩放窗口 |

后端事件：`key-event` `{ code, vk, pressed, isExtended }`、`mouse-event` `{ button, pressed, delta }`（`button` 为 `left` / `right` / `middle` / `x1` / `x2` / `wheel`）、`app-state`。

## 本地开发

前置：Node.js 20+、Rust stable（MSVC 工具链）、WebView2 Runtime（Win10 1809+ / Win11 一般自带）。

```powershell
npm install
npm run tauri dev      # 开发模式
npm run dev            # 仅浏览器预览（DOM 键盘 + 点击键帽模拟，http://localhost:1420）
```

## 构建 Windows 安装包

本地一键构建（PowerShell）：

```powershell
.\build-windows.ps1
```

产物在 `release/`：`LiliKey_1.0.0_x64-setup.exe`（NSIS，当前用户安装）与 `LiliKey-1.0.0-win64-portable.zip`（`lili-key.exe` + README）。

云端构建：推送到 `main` 触发仓库根的 `.github/workflows/build-windows.yml`，矩阵里的 `lili-pet-rigged` 任务会依次跑 `npm install` → `npm run build`（Vite）→ `cargo test`（keymap 单测）→ `npm run tauri build`，并把 `LiliKey_1.0.0_x64-setup.exe` 和 `LiliKey-1.0.0-win64-portable.zip` 上传为 `lili-pet-rigged-windows` artifact。

> 安装包 / 绿色版均未代码签名，首次运行可能出现 SmartScreen 提示，点「更多信息 → 仍要运行」即可。
