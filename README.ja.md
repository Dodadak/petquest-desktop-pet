<div align="center">

# 🐾 PetQuest: Desktop Odyssey

**デスクトップに住む小さな友だち。**
歩き回ったり、ウィンドウの上に登ったり、ふちでお昼寝したり — 文字を入力しているときは、そっとよけてくれます。

[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

![macOS](https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white)
![Windows](https://img.shields.io/badge/Windows%2010%20%2F%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Swift](https://img.shields.io/badge/Swift-F05138?style=for-the-badge&logo=swift&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Version](https://img.shields.io/badge/version-1.0.0-8A2BE2?style=for-the-badge)

<img src="docs/images/demo.gif" alt="PetQuest デモ" width="640">

</div>

---

## ✨ 主な機能

| | |
|---|---|
| 🚶 **自由に歩き回る** | 歩く、ぼーっとする、座る、眠る（💤）を自分で選んで動きます |
| 🪟 **ウィンドウの上で暮らす** | 開いているウィンドウの上に立ち、ウィンドウを動かすとついてきて、ふちに座ったり下にぶら下がったりします |
| 🖐️ **さわれる** | クリックでなでなで（💗）、首根っこをつまんで持ち上げ、画面の向こうへ投げることも — 壁にぶつかり、高いところから落ちると目を回します |
| ⌨️ **じゃまをしない** | 入力中は薄くなり、使っている入力欄から離れます。透明な部分はクリックが通り抜け、フォーカスを奪いません |
| 🎨 **自分のキャラクター** | Aseprite ファイルやスプライトシートを読み込めます — フォルダに入れるだけで登場します |
| 🌐 **4 つの言語** | メニューとメッセージは 한국어 · English · 简体中文 · 日本語 — メニューから切り替えられます |
| 🔄 **ファイル変換** | ファイルをキャラクターにドラッグして、リングから形式を選ぶだけ — 画像、動画 → GIF、Word · Excel · PPT · PDF、PDF ↔ 楽譜、背景削除 |
| 👯 **仲間を増やす** | 何匹でも同時に出せて、いつでもキャラクターを変えられます |
| 🖥️ **マルチモニター & HiDPI** | モニターごとの拡大率に対応し、ディスプレイやタスクバーの位置をまたいで動きます |
| 🪶 **軽い** | ネイティブコードで、ブラウザエンジンもランタイムも不要。Windows 版は約 6 MB の `.exe` ひとつだけ |

---

## 🚀 はじめに

### ダウンロード

すぐに動くビルド（基本キャラクターのみ）は **[`release/`](release)** フォルダにあります — 最新版は **[Releases](../../releases)** からもどうぞ。

| プラットフォーム | ファイル | 起動方法 |
|---|---|---|
| **Windows** | [`release/PetQuest-Windows.zip`](release/PetQuest-Windows.zip) | 解凍して `PetQuest.exe` をダブルクリック |
| **macOS** | [`release/PetQuest-macOS.zip`](release/PetQuest-macOS.zip) | 解凍して `PetQuest.app` を **アプリケーション** に移動して開く |

<details>
<summary><b>⚠️ 「Windows によって PC が保護されました」/「開発元が未確認」と表示されたら？</b></summary>

<br>

アプリにはまだコード署名がないため、最初の一度だけ OS が警告を出します。

**Windows（SmartScreen）**
1. **詳細情報** をクリック
2. **実行** をクリック

それでも起動しない場合：`PetQuest.exe` を右クリック → **プロパティ** → **許可する** にチェック → **OK**。

**macOS（Gatekeeper）**
1. `PetQuest.app` を右クリック → **開く**
2. もう一度 **開く** をクリック

または **システム設定 → プライバシーとセキュリティ** で **このまま開く** をクリックします。

</details>

### 基本操作

| 操作 | 動き |
|---|---|
| **クリック** | なでなで 💗 |
| **ドラッグ** | 首根っこをつまんで持ち上げる |
| **ドラッグしてすばやく離す** | 投げる |
| **右クリック** | メニューを開く |
| **トレイアイコン**（Windows）/ **🎧 メニューバー**（macOS） | キャラクターを探さずにメニューを開く |

メニュー：**ジャンプ · 座る · 寝かせる · ウィンドウに登る · ウィンドウにぶら下がる · キャラクターを変更 · 仲間を追加 · しまう · マイキャラクター · 🌐 言語 · 終了**
（Windows には **Windows 起動時に自動実行** もあります。）

> 最初は英語で起動します。メニュー → **🌐 Language** からいつでも変更できます。

---

## 🎨 カスタムキャラクター

<img src="docs/images/add-character.gif" alt="キャラクターの追加" width="480">

1. メニュー → **マイキャラクター** → **キャラクターフォルダを開く**
2. ファイルを入れます。数秒で変換されて追加されます。

メニュー → **マイキャラクター** → **読み込む…** からも追加できます。

| 形式 | macOS | Windows |
|---|:---:|:---:|
| `.aseprite` / `.ase` | ✅ *（Aseprite アプリが必要）* | ✅ *（直接読み込み、Aseprite 不要）* |
| Aseprite スプライトシート（`.png` + `.json`、配列、タグ付き） | ✅ | ✅ |
| 変換済みの PetQuest `.png` + `.json` | ✅ *（フォルダに入れる）* | ✅ |

### アニメーションタグ

Aseprite のタグ名は次のようにしてください：

| タグ | 必須 | 用途 |
|---|:---:|---|
| `Walk_Left`, `Walk_Right` | ✅ | 歩く |
| `Front_Idle` | ✅ | 立っている |
| `Fall_Down` | ✅ | 落ちる / 着地（500 ms 以上のフレームを置くと「目を回す」間になります） |
| `Head_Pat` | | なでられる |
| `Scruff_Lift`, `Scruff_Hold` | | 持ち上げられる |
| `Sit_Down`, `Sit_Idle`, `Sit_Up` | | 座る |
| `Jump` | | ジャンプ |
| `Window_Grab`, `Window_Hang` | | ウィンドウにぶら下がる |
| `Wall_Bump_Left`, `Wall_Bump_Right` | | 画面の端にぶつかる |
| `Thrown_Wall_Left`, `Thrown_Wall_Right` | | 投げられて壁にぶつかる |

省略できるタグがない場合は、その動きをしないだけです。

### 📐 Aseprite ファイルのチェックリスト

> 💡 いちばん簡単な始め方：[`PetQuest-Mak/art/main.aseprite`](PetQuest-Mak/art/main.aseprite) を開いて描き直すこと。タグはすべて設定済みです。

**キャンバスとレイヤー**
- すべてのフレームを同じキャンバスサイズにします。
- 背景は **透明** にします。
- **表示中のレイヤー** だけが使われます。非表示レイヤー、参照レイヤー、非表示グループ内のレイヤーは無視されるので、下描きや背景レイヤーは非表示にしてください。

**タグ名**
- 上の表と **まったく同じ** つづりにします（大文字小文字と `_` を区別）。
- タグはフレームの範囲です。その範囲のフレームがそのアニメーションになります。

**足元とサイズ**
- **`Walk_Left` / `Walk_Right` のフレームでいちばん下のピクセルが地面です。** 足より下に何か（影など）を描くと、キャラクターが浮いてしまいます。
- **`Front_Idle` の最初のフレーム** が立っているときの高さになり、ウィンドウに登るときやふちに座るときに使われます。
- **歩く速さは自動で計算されます。** 歩行フレームの両足の間隔から求めるので、両足が地面に着いているように描いてください（そうでない場合は標準の速さで歩きます）。

**タイミング**
- Aseprite で設定したフレームの長さが使われます。各タグはフレームの平均の長さで再生されます。

**各アニメーションの使われ方**

| タグ | 描き方 |
|---|---|
| `Walk_Left`, `Walk_Right` | 横向きの歩行ループ |
| `Front_Idle` | 正面向きの待機ループ |
| `Fall_Down` | この順番で：**空中で落ちる → 着地 → 500 ms 以上止まるフレーム（目を回す）→ 起き上がる。** 止まるフレームの長さが目を回す時間になります。500 ms 以上のフレームがない場合は、自動で 1 秒の間が入ります |
| `Jump` | **4 フレーム以上**、この順番で：かがむ → 跳ぶ → 空中 → 着地。うっすら残った半透明のピクセルは自動で消されます |
| `Sit_Down` → `Sit_Idle` → `Sit_Up` | 座る → 座っているループ → 立ち上がる |
| `Scruff_Lift` → `Scruff_Hold` | 持ち上げられる → 持たれている間のぶらぶらループ |
| `Window_Grab` → `Window_Hang` | ウィンドウのふちをつかむ → ぶら下がりループ |
| `Thrown_Wall_Left`, `Thrown_Wall_Right` | 壁にぶつかる。壁をずり落ちる間は **最後のフレーム** が表示されます |
| `Head_Pat`, `Wall_Bump_Left`, `Wall_Bump_Right` | 描いたとおりに再生 |

問題がある場合（必須タグがない、フレームサイズがばらばら、絵が空など）は、読み込むときに理由を教えてくれます。

---

## 🔄 ファイル変換

<img src="docs/images/file-converter.png" alt="ファイル変換リング" width="420">

ファイルを **キャラクターの近くに** ドラッグすると、変換できる形式のリングが表示されます。
マウスを形式に合わせて離すと、キャラクターが変換して Finder / エクスプローラーで新しいファイルを見せてくれます。

- **元のファイルの隣に** 新しいファイルとして保存されます（`photo.png` → `photo.jpg`）。元のファイルはそのままです。
- 真ん中で離すか、離れるとキャンセルされます。
- 複数のファイルをまとめてドロップすると、全部変換されます。

| 元のファイル | 変換先 | macOS | Windows |
|---|---|:---:|:---:|
| 画像（png, jpg, heic, webp, gif, tiff, bmp） | PNG · JPG · GIF · TIFF · BMP | ✅ | ✅ |
| | HEIC | ✅ | |
| | PDF | ✅ | ✅ |
| | Remove BG（背景が透明な PNG） | ✅ *（macOS 14 以降）* | |
| 動画（mp4, mov, m4v） | GIF *（最初の 10 秒、480 px）* | ✅ | ✅ |
| 文書（txt, md, rtf, html） | PDF | ✅ | txt · md |
| Word · HWP（doc, docx, odt, rtf, hwp） | PDF · DOCX · TXT | ✅ *（[LibreOffice](https://www.libreoffice.org) が必要）* | ✅ *（LibreOffice が必要）* |
| Excel（xls, xlsx, ods, csv） | PDF · XLSX · CSV | ✅ *（LibreOffice が必要）* | ✅ *（LibreOffice が必要）* |
| PowerPoint（ppt, pptx, odp） | PDF · PPTX | ✅ *（LibreOffice が必要）* | ✅ *（LibreOffice が必要）* |
| PDF | DOCX | ✅ *（LibreOffice が必要）* | ✅ *（LibreOffice が必要）* |
| | PNG *（全ページ）* · TXT | ✅ | |
| | MuseScore 楽譜（`.mscz`） | ✅ *（[Audiveris](https://github.com/Audiveris/audiveris/releases) + MuseScore が必要）* | ✅ *（Audiveris + MuseScore が必要）* |
| MuseScore 楽譜（`.mscz`） | PDF | ✅ *（MuseScore が必要）* | ✅ *（MuseScore が必要）* |

> Windows では、ファイルがキャラクター本体に触れたときにリングが開きます。
> HWP は古い HWP 97 ファイルのみ開けます（LibreOffice の制限）。PDF → 楽譜は印刷された楽譜を認識する機能で、手書きには対応していません。結果を確認してください。
> macOS：PDF → 楽譜 は読み取れないページを飛ばし、残りを 1 つの楽譜にまとめます。Audiveris をソースからビルドした場合は、`app/build/install/app` フォルダを `~/Applications/Audiveris` にコピーしてください。

---

## 🛠️ ソースからビルド

<details>
<summary><b>🍎 macOS</b></summary>

<br>

**必要なもの：** Xcode Command Line Tools (`xcode-select --install`)

```bash
cd PetQuest-Mak
./build.sh
open build/PetQuest.app
```

</details>

<details>
<summary><b>🪟 Windows — Windows 上で</b></summary>

<br>

**必要なもの：** [Rust](https://rustup.rs) (stable). インストーラー用： [Inno Setup 6](https://jrsoftware.org/isdl.php)

```powershell
cd PetQuest-Windows
cargo build --release
# → target\release\PetQuest.exe

# インストーラー（任意）
powershell -ExecutionPolicy Bypass -File build.ps1
# → dist\PetQuest-Setup-1.0.0.exe
```

</details>

<details>
<summary><b>🔁 Windows — macOS からクロスコンパイル</b></summary>

<br>

```bash
brew install mingw-w64
rustup target add x86_64-pc-windows-gnu

cd PetQuest-Windows
./build-windows.sh
# → dist/PetQuest.exe
```

</details>

### 🧪 テスト

キャラクターの動きと Aseprite 変換はプラットフォームに依存しないので、テストは macOS や Linux でも動きます：

```bash
cd PetQuest-Windows
cargo test
```

---

## 🧩 拡張機能（DLC）

どちらのアプリも、本体に手を入れずにプラグインのように機能を追加できます：

- **コード** — `DLC/` にファイルを入れると（macOS は `*.swift`、Windows は `*.rs`）ビルドが自動で取り込みます。ファイルを消せばその機能はなくなり、ほかはそのままビルドできます。
- **アセット** — 追加のキャラクターやスプライトは、`DLC/` にそのまま置くか、暗号化された `dlc.pak`（AES-256-GCM）ひとつにまとめられます。そのまま置いたファイルが優先されるので、開発が楽です。

このリポジトリには基本キャラクターだけが入っています。

---

## 📁 プロジェクト構成

```
.
├── PetQuest-Mak/              # macOS アプリ（Swift + AppKit）
│   ├── Sources/
│   │   ├── main.swift         # アプリ、キャラクターの動き、ウィンドウ、メニュー
│   │   ├── Importer.swift     # Aseprite → PetQuest スプライト変換
│   │   ├── Converter.swift    # ファイル変換 + リング
│   │   ├── Lang.swift         # メニューの言語（韓/英/中/日）
│   │   └── DLCPack.swift      # 暗号化アセットパックの読み込み
│   ├── Resources/             # 基本キャラクター + アプリアイコン
│   ├── characters/            # ここにキャラクターを入れる（開発ビルド）
│   ├── art/                   # 基本キャラクターの元ファイル（.aseprite）
│   ├── tools/                 # 補助スクリプト
│   └── build.sh
│
└── PetQuest-Windows/          # Windows アプリ（Rust + Win32 + Direct2D）
    ├── src/
    │   ├── app.rs             # アプリのループ、メニュー、キャラクター管理
    │   ├── pet.rs             # キャラクターの頭脳（状態機械 + 物理）
    │   ├── pet_window.rs      # キャラクターごとのレイヤードウィンドウ
    │   ├── render.rs          # Direct2D 描画
    │   ├── window_scan.rs     # ほかのウィンドウ、モニター、入力の検出
    │   ├── aseprite.rs        # .aseprite の直接読み込み
    │   ├── importer.rs        # スプライト変換（macOS と同じ出力）
    │   ├── convert*.rs        # ファイル変換（GIF/PDF 書き出し、WIC、Media Foundation）
    │   ├── ring.rs            # リング + ドラッグ＆ドロップ
    │   ├── lang.rs            # メニューの言語（韓/英/中/日）
    │   └── ...
    ├── characters/            # ここにキャラクターを入れる（開発ビルド）
    ├── assets/                # 基本キャラクター + アイコン
    ├── installer/             # Inno Setup スクリプト
    ├── tests/fixtures/
    └── build-windows.sh / build.ps1
```

---

## ⚙️ 技術スタック

| | macOS | Windows |
|---|---|---|
| 言語 | Swift | Rust (2021) |
| UI / ウィンドウ | AppKit | [`windows-rs`](https://github.com/microsoft/windows-rs) による Win32 |
| 描画 | Core Graphics（`NSView`） | Direct2D + レイヤードウィンドウ |
| 暗号 | CryptoKit | `aes-gcm` |
| 配布形式 | `.app` バンドル | `.exe` ひとつ + Inno Setup インストーラー |

Electron も WebView も .NET ランタイムも使っていません。

---

## 🩺 トラブルシューティング

| | macOS | Windows |
|---|---|---|
| ログファイル | `~/Library/Logs/PetQuest.log` | `%LOCALAPPDATA%\PetQuest\log.txt` |
| キャラクターフォルダ | `~/Library/Application Support/PetQuest/Characters` | `PetQuest.exe` の隣の `characters\` |

バグを見つけたら、[Issue を作成](../../issues) してログを添付してください。

---

## 🤝 コントリビュート

Issue やプルリクエストは大歓迎です！
機能を追加するときは、本体を小さく保つために `DLC/` の拡張機能にすることも検討してください。

## 📄 ライセンス

未定

<div align="center">
<br>
💗 とたくさんのピクセルで作りました。
</div>
