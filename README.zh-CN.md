<div align="center">

# 🐾 PetQuest: Desktop Odyssey

**住在你桌面上的小伙伴。**
它会在桌面上散步、爬到窗口上、在窗口边缘打盹——你打字的时候，它还会悄悄让开。

[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

![macOS](https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white)
![Windows](https://img.shields.io/badge/Windows%2010%20%2F%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Swift](https://img.shields.io/badge/Swift-F05138?style=for-the-badge&logo=swift&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Version](https://img.shields.io/badge/version-1.0.0-8A2BE2?style=for-the-badge)

<img src="docs/images/demo.gif" alt="PetQuest 演示" width="640">

</div>

---

## ✨ 功能

| | |
|---|---|
| 🚶 **自由漫步** | 自己走路、发呆、坐下休息，困了还会睡觉（💤） |
| 🪟 **住在窗口上** | 站在打开的窗口上，窗口移动时跟着走，坐在窗口边缘，挂在窗口底边 |
| 🖐️ **亲手互动** | 点击摸摸头（💗），拎起后颈，一把扔出去——撞墙会弹开，从高处摔下会头晕 |
| ⌨️ **不打扰你** | 打字时变透明，并主动避开你正在使用的输入框。透明区域可点击穿透，也不会抢走焦点 |
| 🎨 **导入自己的角色** | 把 Aseprite 文件或精灵图放进文件夹就能添加 |
| 🌐 **4 种语言** | 菜单和提示支持 한국어 · English · 简体中文 · 日本語，可在菜单中切换 |
| 🔄 **文件转换器** | 把文件拖给角色，在圆环里选格式就完成——图片格式、视频 → GIF、Word/Excel/PPT/PDF 转换、PDF ↔ 乐谱、抠图 |
| 👯 **呼朋唤友** | 同时召唤多只，随时更换角色 |
| 🖥️ **多显示器 · 高分屏** | 支持每台显示器独立缩放、多屏幕以及不同的任务栏位置 |
| 🪶 **轻量** | 原生代码，无浏览器内核、无运行时。Windows 版只有一个约 6 MB 的 `.exe` |

---

## 🚀 快速开始

### 下载

可直接运行的版本（仅含基础角色）在 **[`release/`](release)** 文件夹中，也可以在 **[Releases](../../releases)** 下载。

| 平台 | 文件 | 运行方式 |
|---|---|---|
| **Windows** | [`release/PetQuest-Windows.zip`](release/PetQuest-Windows.zip) | 解压后双击 `PetQuest.exe` |
| **macOS** | [`release/PetQuest-macOS.zip`](release/PetQuest-macOS.zip) | 解压后把 `PetQuest.app` 拖到 **应用程序** 文件夹再打开 |

<details>
<summary><b>⚠️ 出现 "Windows 已保护你的电脑" / "无法验证开发者" 提示？</b></summary>

<br>

应用暂时没有代码签名，所以系统会在第一次运行时提示。这不是病毒。

**Windows（SmartScreen）**
1. 点击 **更多信息**
2. 点击 **仍要运行**

如果还是打不开：右键 `PetQuest.exe` → **属性** → 勾选 **解除锁定** → **确定**

**macOS（Gatekeeper）**
1. 右键 `PetQuest.app` → **打开**
2. 再次点击 **打开**

或者前往 **系统设置 → 隐私与安全性**，点击 **仍要打开**。

</details>

### 基本操作

| 操作 | 效果 |
|---|---|
| **点击** | 摸摸头 💗 |
| **拖动** | 拎起后颈 |
| **拖动后快速松开** | 扔出去 |
| **右键** | 打开菜单 |
| **托盘图标**（Windows）/ **🎧 菜单栏**（macOS） | 不用找到角色也能打开菜单 |

菜单项：**跳跃 · 坐下 · 睡觉 · 爬上窗口 · 挂在窗口上 · 更换角色 · 添加朋友 · 收起 · 我的角色 · 🌐 语言 · 退出**
（Windows 还有 **开机自动启动**。）

> 应用默认使用英语，可随时在菜单 → **🌐 Language** 中切换。

---

## 🎨 自定义角色

<img src="docs/images/add-character.gif" alt="添加角色" width="480">

1. 菜单 → **我的角色** → **打开角色文件夹**
2. 把文件放进去，几秒钟后就会自动转换并添加。

也可以用 菜单 → **我的角色** → **导入…**

| 格式 | macOS | Windows |
|---|:---:|:---:|
| `.aseprite` / `.ase` | ✅ *（需要安装 Aseprite）* | ✅ *（直接读取，无需 Aseprite）* |
| Aseprite 精灵图（`.png` + `.json`，数组格式，含标签） | ✅ | ✅ |
| 已转换的 PetQuest `.png` + `.json` | ✅ *（放进文件夹）* | ✅ |

### 动画标签

请按以下名称设置 Aseprite 标签：

| 标签 | 必需 | 用途 |
|---|:---:|---|
| `Walk_Left`, `Walk_Right` | ✅ | 走路 |
| `Front_Idle` | ✅ | 站立 |
| `Fall_Down` | ✅ | 下落 · 摔倒（某一帧停留 ≥ 500 ms 会变成"头晕"停顿） |
| `Head_Pat` | | 被摸头 |
| `Scruff_Lift`, `Scruff_Hold` | | 被拎起 |
| `Sit_Down`, `Sit_Idle`, `Sit_Up` | | 坐下 |
| `Jump` | | 跳跃 |
| `Window_Grab`, `Window_Hang` | | 挂在窗口上 |
| `Wall_Bump_Left`, `Wall_Bump_Right` | | 走到屏幕边缘时撞到 |
| `Thrown_Wall_Left`, `Thrown_Wall_Right` | | 被扔出后撞墙 |

非必需的标签可以没有，角色只是不会做那个动作。

### 📐 Aseprite 文件要求

> 💡 最简单的方法：打开 [`PetQuest-Mak/art/main.aseprite`](PetQuest-Mak/art/main.aseprite) 在上面重新绘制，所有标签都已经设置好了。

**画布 · 图层**
- 所有帧的画布尺寸必须相同。
- 背景保持 **透明**。
- 只使用 **可见图层**。隐藏图层、参考（Reference）图层以及隐藏组里的图层都会被忽略——请把草稿和背景图层隐藏。

**标签名称**
- 请与上表 **完全一致**（区分大小写，包含 `_`）。
- 标签是一段帧范围，范围内的帧就是该动画。

**脚 · 尺寸**
- **`Walk_Left` / `Walk_Right` 帧中最低的像素就是地面。** 不要在脚下画影子之类的东西，否则角色会浮在空中。
- **`Front_Idle` 的第一帧** 决定站立高度，用于爬上窗口和坐在边缘。
- **走路速度会自动计算**：根据走路帧中两只脚之间的距离测量步幅，请画出两只脚都着地的样子（测不到时使用默认速度）。

**时间**
- 直接使用你在 Aseprite 中设置的帧时长。每个标签按其帧的平均时长播放。

**各动画的画法**

| 标签 | 画法 |
|---|---|
| `Walk_Left`, `Walk_Right` | 侧面走路循环 |
| `Front_Idle` | 正面站立循环 |
| `Fall_Down` | 按此顺序：**空中下落 → 落地 → 某一帧停留 ≥ 500 ms（头晕）→ 爬起来。** 该帧的时长就是头晕的时间。没有 ≥ 500 ms 的帧时会自动拆分，头晕 1 秒 |
| `Jump` | **至少 4 帧**，依次为：蹲下 → 起跳 → 空中 → 落地。模糊的半透明杂点会被自动清除 |
| `Sit_Down` → `Sit_Idle` → `Sit_Up` | 坐下 → 坐着循环 → 站起 |
| `Scruff_Lift` → `Scruff_Hold` | 被拎起 → 被拎着晃动循环 |
| `Window_Grab` → `Window_Hang` | 抓住窗口边缘 → 挂着循环 |
| `Thrown_Wall_Left`, `Thrown_Wall_Right` | 撞墙。**最后一帧** 用于沿墙滑下 |
| `Head_Pat`, `Wall_Bump_Left`, `Wall_Bump_Right` | 按画好的样子播放 |

如果不符合要求（缺少必需标签、帧尺寸不同、画面为空），导入时会提示原因。

---

## 🔄 文件转换器

<img src="docs/images/file-converter.png" alt="文件转换圆环菜单" width="420">

把文件 **拖到角色附近**，会弹出一个圆环，显示可以转换的格式。
把鼠标移到想要的格式上松开，角色就会完成转换，并在 访达 / 资源管理器 中显示新文件。

- 在 **原文件旁边** 保存为新文件（`照片.png` → `照片.jpg`），原文件不会改动。
- 在中间松开或移出圆环即可取消。
- 一次拖入多个文件会全部转换。

| 原文件 | 目标格式 | macOS | Windows |
|---|---|:---:|:---:|
| 图片（png、jpg、heic、webp、gif、tiff、bmp） | PNG · JPG · GIF · TIFF · BMP | ✅ | ✅ |
| | HEIC | ✅ | |
| | PDF | ✅ | ✅ |
| | Remove BG（透明背景 PNG） | ✅ *（macOS 14 及以上）* | |
| 视频（mp4、mov、m4v） | GIF *（前 10 秒，480px）* | ✅ | ✅ |
| 文档（txt、md、rtf、html） | PDF | ✅ | txt · md |
| Word · HWP（doc、docx、odt、rtf、hwp） | PDF · DOCX · TXT | ✅ *（需要 [LibreOffice](https://www.libreoffice.org)）* | ✅ *（需要 LibreOffice）* |
| Excel（xls、xlsx、ods、csv） | PDF · XLSX · CSV | ✅ *（需要 LibreOffice）* | ✅ *（需要 LibreOffice）* |
| PowerPoint（ppt、pptx、odp） | PDF · PPTX | ✅ *（需要 LibreOffice）* | ✅ *（需要 LibreOffice）* |
| PDF | DOCX | ✅ *（需要 LibreOffice）* | ✅ *（需要 LibreOffice）* |
| | PNG *（每一页）* · TXT | ✅ | |
| | MuseScore 乐谱（`.mscz`） | ✅ *（需要 [Audiveris](https://github.com/Audiveris/audiveris/releases) + MuseScore）* | ✅ *（需要 Audiveris + MuseScore）* |
| MuseScore 乐谱（`.mscz`） | PDF | ✅ *（需要 MuseScore）* | ✅ *（需要 MuseScore）* |

> 在 Windows 上，文件需要直接碰到角色才会弹出圆环。
> HWP 只能打开旧的 HWP 97 文件（LibreOffice 的限制）。PDF → 乐谱识别的是印刷乐谱，不支持手写，请检查结果。
> macOS：PDF → 乐谱 会跳过无法识别的页面，并把其余部分合并成一份乐谱。如果你是从源码构建的 Audiveris，把 `app/build/install/app` 文件夹复制到 `~/Applications/Audiveris` 即可。

---

## 🛠️ 从源码构建

<details>
<summary><b>🍎 macOS</b></summary>

<br>

**需要：** Xcode Command Line Tools（`xcode-select --install`）

```bash
cd PetQuest-Mak
./build.sh
open build/PetQuest.app
```

</details>

<details>
<summary><b>🪟 Windows — 在 Windows 上</b></summary>

<br>

**需要：** [Rust](https://rustup.rs)（stable）。制作安装包需要 [Inno Setup 6](https://jrsoftware.org/isdl.php)

```powershell
cd PetQuest-Windows
cargo build --release
# → target\release\PetQuest.exe

# 安装包（可选）
powershell -ExecutionPolicy Bypass -File build.ps1
# → dist\PetQuest-Setup-1.0.0.exe
```

</details>

<details>
<summary><b>🔁 Windows — 在 macOS 上交叉编译</b></summary>

<br>

```bash
brew install mingw-w64
rustup target add x86_64-pc-windows-gnu

cd PetQuest-Windows
./build-windows.sh
# → dist/PetQuest.exe
```

</details>

### 🧪 测试

角色行为和 Aseprite 转换器与平台无关，所以在 macOS 和 Linux 上也能运行测试：

```bash
cd PetQuest-Windows
cargo test
```

---

## 🧩 扩展（DLC）

两个应用都支持插件式扩展，无需修改核心代码：

- **代码** — 把文件放进 `DLC/`（macOS 用 `*.swift`，Windows 用 `*.rs`），构建时会自动包含。删除文件即可移除该功能，其余部分照常构建。
- **素材** — 额外的角色和图片可以作为散文件放在 `DLC/` 中，也可以打包成一个加密的 `dlc.pak`（AES-256-GCM）。散文件优先于打包文件，方便开发。

本仓库只包含基础角色。

---

## 📁 项目结构

```
.
├── PetQuest-Mak/              # macOS 应用（Swift + AppKit）
│   ├── Sources/
│   │   ├── main.swift         # 应用、角色行为、窗口、菜单
│   │   ├── Importer.swift     # Aseprite → PetQuest 精灵转换
│   │   ├── Converter.swift    # 文件转换器 + 圆环菜单
│   │   ├── Lang.swift         # 菜单语言（韩/英/中/日）
│   │   └── DLCPack.swift      # 读取加密素材包
│   ├── Resources/             # 基础角色 + 应用图标
│   ├── characters/            # 把角色文件放这里（自行构建时）
│   ├── art/                   # 基础角色源文件（.aseprite）
│   ├── tools/                 # 辅助脚本
│   └── build.sh
│
└── PetQuest-Windows/          # Windows 应用（Rust + Win32 + Direct2D）
    ├── src/
    │   ├── app.rs             # 主循环、菜单、角色管理
    │   ├── pet.rs             # 角色大脑（状态机 + 物理）
    │   ├── pet_window.rs      # 每个角色一个分层窗口
    │   ├── render.rs          # Direct2D 渲染
    │   ├── window_scan.rs     # 其他窗口 · 显示器 · 打字检测
    │   ├── aseprite.rs        # 原生 .aseprite 解析
    │   ├── importer.rs        # 精灵转换（与 macOS 输出一致）
    │   ├── convert*.rs        # 文件转换器（GIF/PDF 写入、WIC、Media Foundation）
    │   ├── ring.rs            # 圆环菜单 + 拖放
    │   ├── lang.rs            # 菜单语言（韩/英/中/日）
    │   └── ...
    ├── characters/            # 把角色文件放这里（自行构建时）
    ├── assets/                # 基础角色 + 图标
    ├── installer/             # Inno Setup 脚本
    ├── tests/fixtures/
    └── build-windows.sh / build.ps1
```

---

## ⚙️ 技术栈

| | macOS | Windows |
|---|---|---|
| 语言 | Swift | Rust (2021) |
| UI · 窗口 | AppKit | Win32（[`windows-rs`](https://github.com/microsoft/windows-rs)） |
| 渲染 | Core Graphics（`NSView`） | Direct2D + 分层窗口 |
| 加密 | CryptoKit | `aes-gcm` |
| 打包 | `.app` 包 | 单个 `.exe` + Inno Setup 安装包 |

没有 Electron、WebView 或 .NET 运行时。

---

## 🩺 故障排查

| | macOS | Windows |
|---|---|---|
| 日志文件 | `~/Library/Logs/PetQuest.log` | `%LOCALAPPDATA%\PetQuest\log.txt` |
| 角色文件夹 | `~/Library/Application Support/PetQuest/Characters` | `PetQuest.exe` 旁边的 `characters\` |

发现 Bug？请附上日志并[提交 Issue](../../issues)。

---

## 🤝 参与贡献

欢迎提交 Issue 和 Pull Request！
如果要添加新功能，建议做成 `DLC/` 扩展，让核心保持精简。

## 📄 许可证

待定

<div align="center">
<br>
用 💗 和许许多多的像素制作。
</div>
