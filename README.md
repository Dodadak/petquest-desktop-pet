<div align="center">

# 🐾 PetQuest: Desktop Odyssey

**A tiny friend that lives on your desktop.**
It walks around, climbs onto your windows, naps on the edges — and politely gets out of your way while you type.

[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

![macOS](https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white)
![Windows](https://img.shields.io/badge/Windows%2010%20%2F%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Swift](https://img.shields.io/badge/Swift-F05138?style=for-the-badge&logo=swift&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Version](https://img.shields.io/badge/version-1.0.0-8A2BE2?style=for-the-badge)

<img src="docs/images/demo.gif" alt="PetQuest demo" width="640">

</div>

---

## ✨ Features

| | |
|---|---|
| 🚶 **Free roaming** | Walks, idles, sits down and falls asleep (💤) all on its own |
| 🪟 **Lives on your windows** | Stands on top of open windows, follows them when you move them, sits on their edges, hangs from the bottom |
| 🖐️ **Hands-on** | Click to pat (💗), grab it by the scruff, toss it across the screen — it bonks off walls and gets dizzy after a big fall |
| ⌨️ **Stays out of your way** | Fades while you type and steps away from the text field you're using. Transparent pixels are click-through, and it never steals focus |
| 🎨 **Bring your own character** | Import any Aseprite file or sprite sheet — drop it in a folder and it shows up |
| 🔄 **File converter** | Drag a file onto your pet, pick a format from the ring, done — images, videos to GIF, Word · Excel · PPT · PDF, PDF ↔ sheet music, background removal |
| 🌐 **4 languages** | Menus and messages in 한국어 · English · 简体中文 · 日本語 — pick one from the menu |
| 👯 **Make friends** | Run several pets at once and swap characters any time |
| 🖥️ **Multi-monitor & HiDPI** | Per-monitor scaling, works across displays and taskbar positions |
| 🪶 **Lightweight** | Native code, no browser engine, no runtime. One ~6 MB `.exe` on Windows |

---

## 🚀 Getting Started

### Download

Ready-to-run builds (base character only) are in the **[`release/`](release)** folder — or grab the latest from **[Releases](../../releases)**.

| Platform | File | How to run |
|---|---|---|
| **Windows** | [`release/PetQuest-Windows.zip`](release/PetQuest-Windows.zip) | Unzip and double-click `PetQuest.exe` |
| **macOS** | [`release/PetQuest-macOS.zip`](release/PetQuest-macOS.zip) | Unzip, move `PetQuest.app` to **Applications** and open it |

<details>
<summary><b>⚠️ "Windows protected your PC" / "unidentified developer" warning?</b></summary>

<br>

The app isn't code-signed yet, so your OS shows a one-time warning.

**Windows (SmartScreen)**
1. Click **More info**
2. Click **Run anyway**

If it still won't start: right-click `PetQuest.exe` → **Properties** → check **Unblock** → **OK**.

**macOS (Gatekeeper)**
1. Right-click `PetQuest.app` → **Open**
2. Click **Open** again

Or go to **System Settings → Privacy & Security** and click **Open Anyway**.

</details>

### Basic controls

| Action | What happens |
|---|---|
| **Click** | Pat 💗 |
| **Drag** | Pick it up by the scruff |
| **Drag & release fast** | Throw it |
| **Right-click** | Open the menu |
| **Tray icon** (Windows) / **🎧 menu bar** (macOS) | Open the menu without finding the pet |

From the menu: **Jump · Sit · Sleep · Climb window · Hang from window · Change character · Add friend · Put away · My characters · 🌐 Language · Quit**
(Windows also has **Start with Windows**.)

> The app starts in English. Change it any time from Menu → **🌐 Language**.

---

## 🎨 Custom Characters

<img src="docs/images/add-character.gif" alt="Adding a character" width="480">

1. Menu → **My characters** → **Open character folder**
2. Drop your file in. It's converted and added within a few seconds.

Or use Menu → **My characters** → **Import…**

| Format | macOS | Windows |
|---|:---:|:---:|
| `.aseprite` / `.ase` | ✅ *(needs the Aseprite app installed)* | ✅ *(read natively, no Aseprite needed)* |
| Aseprite sprite sheet (`.png` + `.json`, array, with tags) | ✅ | ✅ |
| Already-converted PetQuest `.png` + `.json` | ✅ *(drop into the folder)* | ✅ |

### Animation tags

Name your Aseprite tags like this:

| Tag | Required | Used for |
|---|:---:|---|
| `Walk_Left`, `Walk_Right` | ✅ | Walking |
| `Front_Idle` | ✅ | Standing around |
| `Fall_Down` | ✅ | Falling / crashing (hold a frame ≥ 500 ms to make a "dizzy" pause) |
| `Head_Pat` | | Being patted |
| `Scruff_Lift`, `Scruff_Hold` | | Being picked up |
| `Sit_Down`, `Sit_Idle`, `Sit_Up` | | Sitting |
| `Jump` | | Jumping |
| `Window_Grab`, `Window_Hang` | | Hanging from a window |
| `Wall_Bump_Left`, `Wall_Bump_Right` | | Walking into a screen edge |
| `Thrown_Wall_Left`, `Thrown_Wall_Right` | | Hitting a wall after a throw |

Missing optional tags are simply skipped — the pet just won't do that move.

### 📐 Aseprite file checklist

> 💡 The easiest start: open [`PetQuest-Mak/art/main.aseprite`](PetQuest-Mak/art/main.aseprite) and redraw it. All tags are already set up.

**Canvas & layers**
- Every frame uses the same canvas size.
- Keep the background **transparent**.
- Only **visible layers** are used. Hidden layers, reference layers and layers inside hidden groups are ignored — so hide your sketch or background layer.

**Tag names**
- Spell them **exactly** as in the table above (case-sensitive, with `_`).
- A tag covers a range of frames. The frames in that range become that animation.

**Feet & size**
- The **lowest pixel in the `Walk_Left` / `Walk_Right` frames is the ground.** Don't draw anything below the feet (like a shadow), or the pet will float.
- The **first frame of `Front_Idle`** sets the standing height, used for climbing windows and sitting on edges.
- **Walk speed is calculated automatically** from how far apart the two feet are in the walk frames. Draw both feet touching the ground so the step can be measured (otherwise it walks at a default speed).

**Timing**
- The frame durations you set in Aseprite are used. Each tag plays at the average duration of its frames.

**How each animation is used**

| Tag | How to draw it |
|---|---|
| `Walk_Left`, `Walk_Right` | A walking loop, side view |
| `Front_Idle` | A standing loop, facing front |
| `Fall_Down` | In this order: **falling in the air → landing → one frame held ≥ 500 ms (dizzy) → getting up.** The held frame's duration is how long it stays dizzy. Without a ≥ 500 ms frame, it's split automatically with a 1 s dizzy pause |
| `Jump` | **At least 4 frames**, in order: crouch → take off → in the air → land. Faint semi-transparent stray pixels are cleaned up automatically |
| `Sit_Down` → `Sit_Idle` → `Sit_Up` | Sit down → sitting loop → stand up |
| `Scruff_Lift` → `Scruff_Hold` | Being picked up → dangling loop while held |
| `Window_Grab` → `Window_Hang` | Grabbing the window edge → hanging loop |
| `Thrown_Wall_Left`, `Thrown_Wall_Right` | Hitting the wall. The **last frame** is held while it slides down the wall |
| `Head_Pat`, `Wall_Bump_Left`, `Wall_Bump_Right` | Played as drawn |

If something's wrong (a required tag is missing, frame sizes differ, the drawing is empty), the app tells you why when you import.

---

## 🔄 File Converter

<img src="docs/images/file-converter.png" alt="File converter ring" width="420">

Drag any file **close to your pet** and a ring pops up with the formats it can become.
Move the mouse to a format and let go — the pet converts it and shows the new file in Finder / Explorer.

- Saved **next to the original** as a new file (`photo.png` → `photo.jpg`). The original is never touched.
- Release in the middle or move away to cancel.
- Drop several files at once to convert them all.

| From | To | macOS | Windows |
|---|---|:---:|:---:|
| Images (png, jpg, heic, webp, gif, tiff, bmp) | PNG · JPG · GIF · TIFF · BMP | ✅ | ✅ |
| | HEIC | ✅ | |
| | PDF | ✅ | ✅ |
| | Remove BG (transparent PNG) | ✅ *(macOS 14+)* | |
| Videos (mp4, mov, m4v) | GIF *(first 10 s, 480 px)* | ✅ | ✅ |
| Documents (txt, md, rtf, html) | PDF | ✅ | txt · md |
| Word · HWP (doc, docx, odt, rtf, hwp) | PDF · DOCX · TXT | ✅ *(needs [LibreOffice](https://www.libreoffice.org))* | ✅ *(needs LibreOffice)* |
| Excel (xls, xlsx, ods, csv) | PDF · XLSX · CSV | ✅ *(needs LibreOffice)* | ✅ *(needs LibreOffice)* |
| PowerPoint (ppt, pptx, odp) | PDF · PPTX | ✅ *(needs LibreOffice)* | ✅ *(needs LibreOffice)* |
| PDF | DOCX | ✅ *(needs LibreOffice)* | ✅ *(needs LibreOffice)* |
| | PNG *(every page)* · TXT | ✅ | |
| | MuseScore (`.mscz`) | ✅ *(needs [Audiveris](https://github.com/Audiveris/audiveris/releases) + MuseScore)* | ✅ *(needs Audiveris + MuseScore)* |
| MuseScore (`.mscz`) | PDF | ✅ *(needs MuseScore)* | ✅ *(needs MuseScore)* |

> On Windows the ring opens when the file touches the pet itself.
> HWP: only old HWP 97 files open (LibreOffice limit). PDF → MuseScore reads printed sheet music, not handwriting — check the result.
> macOS: if a page can't be read, PDF → MuseScore skips it and joins the rest into one score. Audiveris built from source works too — copy its `app/build/install/app` folder to `~/Applications/Audiveris`.

---

## 🛠️ Build from Source

<details>
<summary><b>🍎 macOS</b></summary>

<br>

**Requires:** Xcode Command Line Tools (`xcode-select --install`)

```bash
cd PetQuest-Mak
./build.sh
open build/PetQuest.app
```

</details>

<details>
<summary><b>🪟 Windows — on Windows</b></summary>

<br>

**Requires:** [Rust](https://rustup.rs) (stable). For the installer: [Inno Setup 6](https://jrsoftware.org/isdl.php)

```powershell
cd PetQuest-Windows
cargo build --release
# → target\release\PetQuest.exe

# installer (optional)
powershell -ExecutionPolicy Bypass -File build.ps1
# → dist\PetQuest-Setup-1.0.0.exe
```

</details>

<details>
<summary><b>🔁 Windows — cross-compile from macOS</b></summary>

<br>

```bash
brew install mingw-w64
rustup target add x86_64-pc-windows-gnu

cd PetQuest-Windows
./build-windows.sh
# → dist/PetQuest.exe
```

</details>

### 🧪 Tests

The pet's behavior and the Aseprite converter are platform-independent, so tests run on macOS and Linux too:

```bash
cd PetQuest-Windows
cargo test
```

---

## 🧩 Extensions (DLC)

Both apps support plug-in style extensions without touching the core:

- **Code** — drop a file into `DLC/` (`*.swift` on macOS, `*.rs` on Windows) and the build picks it up automatically. Delete the file and the feature is gone; everything else still builds.
- **Assets** — extra characters and sprites can ship as loose files in `DLC/` or as a single encrypted `dlc.pak` (AES-256-GCM). Loose files win over the pack, which makes development easy.

This repository ships with the base character only.

---

## 📁 Project Structure

```
.
├── PetQuest-Mak/              # macOS app (Swift + AppKit)
│   ├── Sources/
│   │   ├── main.swift         # app, pet behavior, windows, menus
│   │   ├── Importer.swift     # Aseprite → PetQuest sprite converter
│   │   ├── Converter.swift    # file converter + drop ring
│   │   ├── Lang.swift         # menu languages (ko/en/zh/ja)
│   │   └── DLCPack.swift      # encrypted asset pack reader
│   ├── Resources/             # base character + app icon
│   ├── characters/            # drop your characters here (dev build)
│   ├── art/                   # base character source (.aseprite)
│   ├── tools/                 # helper scripts
│   └── build.sh
│
└── PetQuest-Windows/          # Windows app (Rust + Win32 + Direct2D)
    ├── src/
    │   ├── app.rs             # app loop, menus, character management
    │   ├── pet.rs             # pet brain (state machine + physics)
    │   ├── pet_window.rs      # one layered window per pet
    │   ├── render.rs          # Direct2D rendering
    │   ├── window_scan.rs     # other windows, monitors, typing detection
    │   ├── aseprite.rs        # native .aseprite parser
    │   ├── importer.rs        # sprite converter (same output as macOS)
    │   ├── convert*.rs        # file converter (GIF/PDF writers, WIC, Media Foundation)
    │   ├── ring.rs            # drop ring + drag & drop
    │   ├── lang.rs            # menu languages (ko/en/zh/ja)
    │   └── ...
    ├── characters/            # drop your characters here (dev build)
    ├── assets/                # base character + icon
    ├── installer/             # Inno Setup script
    ├── tests/fixtures/
    └── build-windows.sh / build.ps1
```

---

## ⚙️ Tech Stack

| | macOS | Windows |
|---|---|---|
| Language | Swift | Rust (2021) |
| UI / Windows | AppKit | Win32 via [`windows-rs`](https://github.com/microsoft/windows-rs) |
| Rendering | Core Graphics (`NSView`) | Direct2D + layered windows |
| Crypto | CryptoKit | `aes-gcm` |
| Packaging | `.app` bundle | single `.exe` + Inno Setup installer |

No Electron, no WebView, no .NET runtime.

---

## 🩺 Troubleshooting

| | macOS | Windows |
|---|---|---|
| Log file | `~/Library/Logs/PetQuest.log` | `%LOCALAPPDATA%\PetQuest\log.txt` |
| Character folder | `~/Library/Application Support/PetQuest/Characters` | `characters\` next to `PetQuest.exe` |

Found a bug? Please [open an issue](../../issues) and attach the log.

---

## 🤝 Contributing

Issues and pull requests are welcome!
If you're adding a feature, consider making it an extension in `DLC/` so the core stays small.

## 📄 License

TBD

<div align="center">
<br>
Made with 💗 and a lot of pixels.
</div>
