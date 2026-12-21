# 狸哩桌宠 · Lili Pet（版本 1 · 原画零走形站姿关节版）

把 Ryne 的狸哩原画（1086×1448 白底插画）拆成 **7 块原画级关节图层**，用 **Tauri 2** 做成一个 Windows 透明置顶桌面宠。
原画像素零重绘、零走形：所有图层共用同一张 1086×1448 画布，按关节 `transform-origin` 绕轴转动。

![preview](docs/preview.png)

## ✨ 特性

| 模块 | 说明 |
| --- | --- |
| 🪟 窗口 | 透明、无边框、始终置顶、不占任务栏（`decorations:false` / `transparent:true` / `alwaysOnTop:true` / `skipTaskbar:true`），左键按住任意处即可拖动 |
| 🫁 待机 | 呼吸起伏（身体绕脚底微拉伸，头/手臂/鳍耳/尾巴同步上浮）、尾巴左右轻摆、鳍耳随机轻抖、头部微晃 |
| ⌨️ 打字反应 | Windows 低级键盘钩子 `WH_KEYBOARD_LL`（独立线程 + 消息循环，永远 `CallNextHookEx`，不拦截、不延迟任何按键）：左半区按键 → `arm_left` 抬手轻敲，右半区 → `arm_right`，Space / Enter → 双手同时抬手 + 尾巴开心摆一下 + 小点头 |
| 🎹 磨砂玻璃小键盘 | 脚前悬浮一块半透明磨砂玻璃迷你键盘，按下的键帽实时点亮并对按键分区发光（左=紫、右=鳍蓝、双手=鲸粉） |
| 🖱️ 托盘菜单 | 缩放 50% / 75% / 100% / 125%（同步改窗口大小）、透明度 100% / 85% / 70%、鼠标穿透开关、开机自启开关（`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` / `LiliPet`）、退出；双击托盘图标把宠物提到最前 |
| 🎨 图标 | 狸哩头像裁切 + 圆角渐变底板生成的多尺寸 `icon.ico`（16–256）与 PNG 图标 |

## 📁 目录结构

```
lili-pet-rigged/
├─ src/                         前端（纯静态，无打包器）
│  ├─ index.html
│  ├─ style.css                 磨砂玻璃键盘 & 舞台
│  ├─ main.js                   关节姿态引擎（呼吸/打字/尾巴/耳朵/拖拽/Tauri 桥）
│  └─ assets/
│     ├─ parts_meta.json        画布尺寸 / 关节轴心 / z-order
│     └─ parts/                 7 张全画布 RGBA 图层（1086×1448）
│        ├─ tail.png            鲸尾（最底层，含髋部隐藏搭片）
│        ├─ body.png            躯干 + 腿 + 短裤（领口/肩线含与头、手臂衔接的隐藏补面）
│        ├─ ear_left.png        左鳍耳（在头发下层，含旋转护边）
│        ├─ ear_right.png       右鳍耳
│        ├─ head.png            头 + 头发 + 鲸鱼发卡
│        ├─ arm_left.png        左臂（自肩关节，含袖子）
│        └─ arm_right.png       右臂（自肩关节，含袖子）
├─ src-tauri/
│  ├─ Cargo.toml
│  ├─ tauri.conf.json
│  ├─ capabilities/default.json
│  ├─ icons/                    icon.ico（16/24/32/48/64/128/256）+ 各尺寸 png
│  └─ src/
│     ├─ main.rs
│     └─ lib.rs                 键盘钩子 / 托盘菜单 / 窗口缩放 / 开机自启 / 设置同步
├─ .github/workflows/build-windows.yml   windows-latest 云端构建
├─ build-windows.ps1            本机一键构建 + 打包
└─ package.json                 仅依赖 @tauri-apps/cli
```

## 🦴 关节轴心（全画布像素，`parts_meta.json` 同名）

| 图层 | 轴心 (x, y) | 说明 | z 序（下→上） |
| --- | --- | --- | --- |
| `tail` | 704, 652 | 髋部尾根 | 1 |
| `body` | 538, 1438 | 脚底中心（呼吸拉伸轴） | 2 |
| `ear_left` | 462, 168 | 左鳍耳根 | 3 |
| `ear_right` | 622, 164 | 右鳍耳根 | 4 |
| `head` | 534, 252 | 颈根 | 5 |
| `arm_left` | 446, 292 | 左肩关节 | 6 |
| `arm_right` | 655, 290 | 右肩关节 | 7 |

> 左右均按**画面方向（观众视角）**命名：`arm_left` 在屏幕左侧，对应键盘左半区。

## 🧵 图层是怎么拆出来的（Python）

用 Python + Pillow + numpy + OpenCV 完成（`work/lili-pet-rigged-tools/build_parts.py`、`gen_icon.py`）：

1. **只抠最外层纯白背景**：从四条边 flood-fill 与边界连通的近白像素（`min(R,G,B) ≥ 230` 且 `max-min ≤ 20`），白色短裤和皮肤高光 100% 不透明；**头发区（y<300）里被发丝围住的每一处近白空洞（≥3px，连发丝卷里的小白点）全部挖掉**，只保留真正的淡紫高光与发卡珠饰。
2. **3px 边界带羽化 + 白底去色污染**：轮廓内 3px 带按「对白方向投影」求 alpha，并按 `C_fg = clip((C_obs − (1−α)·255) / max(α, 0.08), 0, 255)` 反解前景真色；α<0.08 的极淡边缘取最近实心像素色，全透明像素 RGB 也填最近实体色，深色壁纸上也无白边光晕（见 `docs/hair_closeup_dark.png` 发丝特写验收图）。
3. **语义 + 几何分零件**：
   - 头发（高饱和紫蓝）、衬衫（低饱和灰紫）、皮肤（R>B）颜色可分；鳍耳（G−R ≥ −15）与发丝（G−R ≤ −16）可分；
   - 手臂沿「肩缝 → 腋窝间隙中线」折线切开（袖子随手臂）；
   - 尾巴按蓝色连通域提取，并把抗锯齿淡边一并归给尾巴层，另在髋部补一片隐藏搭片藏在短裤后；
   - 每个活动件都在接缝另一侧补了**隐藏补面**（领口后的衣领内衬、肩缝下 12px 渐隐补片、耳根旋转护边），小角度动作不会露洞、露底。
4. 输出 7 张全画布 RGBA PNG + `parts_meta.json`，并渲染 `work/rigged_preview.png` 及极限姿势压力测试图做验收。

## 🔨 构建

### 本机（Windows）

```powershell
# 需要：Rust stable (x86_64-pc-windows-msvc) + Node.js 18+
.\build-windows.ps1
# 产物：
#   dist\LiliPet_0.1.0_x64-setup.exe          NSIS 安装包（当前用户安装）
#   dist\LiliPet-0.1.0-win64-portable.zip     绿色版（lili-pet.exe + README.md）
```

或手动：

```powershell
npm install
npm run tauri build
```

### 云端（GitHub Actions）

推送 tag `v*` 或手动触发 `.github/workflows/build-windows.yml`，在 `windows-latest` 上自动
`npm install` → `npm run tauri build`，上传两个 artifact：

* `LiliPet-windows-setup` → `LiliPet_<version>_x64-setup.exe`
* `LiliPet-windows-portable` → `LiliPet-<version>-win64-portable.zip`

### 开发预览

直接用浏览器打开 `src/index.html` 可看静态姿态与点击键帽测试动画（无 Tauri 时以 50% 缩放预览）。

## ⌨️ 按键分区（与 `src-tauri/src/lib.rs::key_side` 一致）

* **both**：Space、Enter
* **left**：` 1–5 Q W E R T A S D F G Z X C V B、Tab、CapsLock、左 Shift/Ctrl/Alt/Win、Esc
* **right**：6–9 0 Y U I O P H J K L ; N M , . / - = [ ] \ ' ⌫、右 Shift/Ctrl/Alt/Win
* 其余按键（F 区、方向键等）按 left 处理

事件格式：`key-event` → `{ side: "left" | "right" | "both", vk: number, down: boolean }`

## ⚙️ 托盘设置同步

Rust 端持有 `PetSettings { scale, opacity, clickThrough, autostart }`：

* 托盘菜单改动后立刻 `emit("pet-settings")`，前端收到后更新 CSS 缩放/透明度；
* 缩放同时 `window.set_size(1086×scale, 1448×scale)`（逻辑像素）；
* 鼠标穿透直接 `window.set_ignore_cursor_events(bool)`；
* 开机自启调用 `reg add/delete HKCU\...\Run /v LiliPet`（`CREATE_NO_WINDOW`，不闪黑框），写后回读注册表确认勾选状态真实。
* 前端启动时 `invoke("get_settings")` 拉取当前设置。

## 💡 小贴士

* 「鼠标穿透」打开后窗口对鼠标完全透明（点不到宠物也拖不动），键盘钩子仍然生效——想边打字边看狸哩敲键盘就开它，需要拖动时从托盘关掉即可。
* 默认 50% 缩放（窗口 543×724），小屏笔记本刚好；100% / 125% 适合大屏当立绘摆件。
