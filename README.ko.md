<div align="center">

# 🐾 PetQuest: Desktop Odyssey

**내 바탕화면에 사는 작은 친구.**
바탕화면을 걸어 다니고, 창 위에 올라가고, 창 모서리에서 졸다가 — 글을 쓸 때는 슬쩍 비켜 줘요.

[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

![macOS](https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white)
![Windows](https://img.shields.io/badge/Windows%2010%20%2F%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Swift](https://img.shields.io/badge/Swift-F05138?style=for-the-badge&logo=swift&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Version](https://img.shields.io/badge/version-1.0.0-8A2BE2?style=for-the-badge)

<img src="docs/images/demo.gif" alt="PetQuest 데모" width="640">

</div>

---

## ✨ 주요 기능

| | |
|---|---|
| 🚶 **자유롭게 돌아다니기** | 혼자 걷고, 서 있고, 앉아서 쉬다가 잠들어요 (💤) |
| 🪟 **창 위에서 생활** | 열린 창 위에 올라서고, 창을 옮기면 따라오고, 모서리에 걸터앉고, 아랫변에 매달려요 |
| 🖐️ **직접 만지기** | 클릭하면 쓰다듬기(💗), 목덜미 잡고 들기, 휙 던지기 — 벽에 부딪히고, 높이서 떨어지면 어질어질해요 |
| ⌨️ **방해하지 않기** | 글을 쓰는 동안엔 흐려지고, 쓰고 있는 입력 칸은 피해 가요. 투명한 부분은 클릭이 통과하고, 포커스도 뺏지 않아요 |
| 🎨 **내 캐릭터 넣기** | Aseprite 파일이나 스프라이트 시트를 폴더에 넣기만 하면 추가돼요 |
| 🌐 **4개 언어** | 메뉴와 알림을 한국어 · English · 简体中文 · 日本語 중에서 골라 쓸 수 있어요 |
| 🔄 **파일 변환기** | 파일을 캐릭터에게 끌어다 주고 원에서 형식을 고르면 끝 — 이미지 형식, 동영상 → GIF, 워드·엑셀·PPT·PDF 변환, PDF ↔ 악보, 배경 제거까지 |
| 👯 **친구 부르기** | 여러 마리를 동시에 띄우고, 언제든 캐릭터를 바꿀 수 있어요 |
| 🖥️ **멀티 모니터 · 고해상도** | 모니터마다 다른 배율, 여러 화면, 작업 표시줄 위치까지 맞춰요 |
| 🪶 **가벼움** | 네이티브 코드, 브라우저 엔진·런타임 없음. 윈도우는 약 6MB짜리 `.exe` 하나 |

---

## 🚀 시작하기

### 다운로드

바로 실행할 수 있는 버전(기본 캐릭터만 포함)이 **[`release/`](release)** 폴더에 있어요. **[Releases](../../releases)** 에서 받아도 돼요.

| 플랫폼 | 파일 | 실행 방법 |
|---|---|---|
| **Windows** | [`release/PetQuest-Windows.zip`](release/PetQuest-Windows.zip) | 압축을 풀고 `PetQuest.exe` 더블클릭 |
| **macOS** | [`release/PetQuest-macOS.zip`](release/PetQuest-macOS.zip) | 압축을 풀고 `PetQuest.app`을 **응용 프로그램** 폴더로 옮긴 뒤 실행 |

<details>
<summary><b>⚠️ "Windows의 PC 보호" / "확인되지 않은 개발자" 경고가 떠요</b></summary>

<br>

아직 코드 서명이 없어서 처음 한 번 경고가 떠요. 바이러스가 아니에요.

**Windows (SmartScreen)**
1. **추가 정보** 클릭
2. **실행** 클릭

그래도 안 되면: `PetQuest.exe` 우클릭 → **속성** → **차단 해제** 체크 → **확인**

**macOS (Gatekeeper)**
1. `PetQuest.app` 우클릭 → **열기**
2. 다시 **열기** 클릭

또는 **시스템 설정 → 개인정보 보호 및 보안**에서 **그래도 열기**를 눌러 주세요.

</details>

### 기본 조작

| 조작 | 동작 |
|---|---|
| **클릭** | 쓰다듬기 💗 |
| **끌기** | 목덜미 잡고 들기 |
| **끌다가 빠르게 놓기** | 던지기 |
| **우클릭** | 메뉴 열기 |
| **트레이 아이콘** (Windows) / **🎧 메뉴 막대** (macOS) | 캐릭터를 찾지 않고 메뉴 열기 |

메뉴: **점프! · 앉기 · 재우기 · 창 올라가기 · 창에 매달리기 · 캐릭터 변경 · 친구 추가 · 들어가기 · 내 캐릭터 · 🌐 언어 · 종료**
(Windows는 **윈도우 시작할 때 자동 실행**도 있어요.)

> 처음엔 영어로 시작하고, 메뉴 → **🌐 Language**에서 언제든 바꿀 수 있어요.

---

## 🎨 내 캐릭터 넣기

<img src="docs/images/add-character.gif" alt="캐릭터 추가하기" width="480">

1. 메뉴 → **내 캐릭터** → **캐릭터 폴더 열기**
2. 파일을 넣으면 몇 초 안에 변환돼서 추가돼요.

또는 메뉴 → **내 캐릭터** → **가져오기…**

| 형식 | macOS | Windows |
|---|:---:|:---:|
| `.aseprite` / `.ase` | ✅ *(Aseprite 앱 설치 필요)* | ✅ *(직접 읽음, Aseprite 없어도 됨)* |
| Aseprite 스프라이트 시트 (`.png` + `.json`, 배열, 태그 포함) | ✅ | ✅ |
| 이미 변환된 PetQuest `.png` + `.json` | ✅ *(폴더에 넣기)* | ✅ |

### 애니메이션 태그

Aseprite 태그 이름을 이렇게 지어 주세요.

| 태그 | 필수 | 쓰이는 곳 |
|---|:---:|---|
| `Walk_Left`, `Walk_Right` | ✅ | 걷기 |
| `Front_Idle` | ✅ | 서 있기 |
| `Fall_Down` | ✅ | 떨어지기 · 넘어지기 (한 프레임을 500ms 이상 두면 "어질어질" 멈춤이 돼요) |
| `Head_Pat` | | 쓰다듬기 |
| `Scruff_Lift`, `Scruff_Hold` | | 목덜미 잡혀 들리기 |
| `Sit_Down`, `Sit_Idle`, `Sit_Up` | | 앉기 |
| `Jump` | | 점프 |
| `Window_Grab`, `Window_Hang` | | 창에 매달리기 |
| `Wall_Bump_Left`, `Wall_Bump_Right` | | 화면 끝에 부딪히기 |
| `Thrown_Wall_Left`, `Thrown_Wall_Right` | | 던져져서 벽에 부딪히기 |

필수가 아닌 태그는 없어도 돼요. 그 동작만 하지 않아요.

### 📐 Aseprite 파일 조건

> 💡 제일 쉬운 방법: [`PetQuest-Mak/art/main.aseprite`](PetQuest-Mak/art/main.aseprite)를 열어서 그 위에 다시 그리세요. 태그가 전부 들어 있어요.

**캔버스 · 레이어**
- 모든 프레임은 같은 캔버스 크기여야 해요.
- 배경은 **투명**하게 두세요.
- **보이는 레이어만** 쓰여요. 숨긴 레이어, 참고(Reference) 레이어, 숨긴 그룹 안의 레이어는 무시돼요. 스케치·배경 레이어는 숨겨 두세요.

**태그 이름**
- 위 표와 **똑같이** 써 주세요 (대소문자, `_` 포함).
- 태그는 프레임 범위예요. 그 범위의 프레임이 해당 애니메이션이 돼요.

**발 · 크기**
- **`Walk_Left` / `Walk_Right` 프레임에서 가장 아래 픽셀이 땅이에요.** 발보다 아래에 그림자 같은 걸 그리면 캐릭터가 떠 보여요.
- **`Front_Idle`의 첫 프레임**으로 키를 재요. 창에 올라가거나 모서리에 앉을 때 쓰여요.
- **걷는 속도는 자동으로 계산돼요.** 걷기 프레임에서 두 발 사이 거리를 재서 정하니까, 두 발이 땅에 닿게 그려 주세요. (못 재면 기본 속도로 걸어요)

**시간**
- Aseprite에서 정한 프레임 시간(duration)이 그대로 쓰여요. 태그마다 그 프레임들의 평균 시간으로 재생돼요.

**애니메이션별 그리는 법**

| 태그 | 그리는 법 |
|---|---|
| `Walk_Left`, `Walk_Right` | 옆모습으로 걷는 반복 동작 |
| `Front_Idle` | 정면으로 서 있는 반복 동작 |
| `Fall_Down` | 이 순서로: **공중에서 떨어짐 → 땅에 닿음 → 한 프레임을 500ms 이상 (어질어질) → 일어나기.** 길게 둔 프레임의 시간만큼 어질어질해요. 500ms 이상인 프레임이 없으면 자동으로 나눠서 1초 동안 어질어질해요 |
| `Jump` | **4프레임 이상**, 순서대로: 웅크리기 → 뛰어오르기 → 공중 → 착지. 흐릿한 반투명 잔여 픽셀은 자동으로 지워져요 |
| `Sit_Down` → `Sit_Idle` → `Sit_Up` | 앉기 → 앉아 있는 반복 동작 → 일어나기 |
| `Scruff_Lift` → `Scruff_Hold` | 들어 올려짐 → 들린 채로 대롱대롱 반복 |
| `Window_Grab` → `Window_Hang` | 창 모서리 잡기 → 매달린 반복 동작 |
| `Thrown_Wall_Left`, `Thrown_Wall_Right` | 벽에 부딪히기. **마지막 프레임**은 벽을 타고 미끄러져 내려올 때 쓰여요 |
| `Head_Pat`, `Wall_Bump_Left`, `Wall_Bump_Right` | 그린 그대로 재생돼요 |

조건이 안 맞으면 (필수 태그가 없거나, 프레임 크기가 다르거나, 그림이 비어 있으면) 가져올 때 이유를 알려 줘요.

---

## 🔄 파일 변환기

<img src="docs/images/file-converter.png" alt="파일 변환 링 메뉴" width="420">

파일을 **캐릭터 가까이** 끌어오면 바꿀 수 있는 형식이 원으로 떠요.
원하는 형식 위로 마우스를 옮기고 놓으면 캐릭터가 변환해서, Finder / 탐색기에서 새 파일을 보여 줘요.

- **원본 옆에 새 파일**로 저장돼요 (`사진.png` → `사진.jpg`). 원본은 그대로예요.
- 가운데에서 놓거나 원 밖으로 나가면 취소돼요.
- 여러 파일을 한 번에 놓으면 전부 변환해요.

| 원본 | 바꿀 형식 | macOS | Windows |
|---|---|:---:|:---:|
| 이미지 (png, jpg, heic, webp, gif, tiff, bmp) | PNG · JPG · GIF · TIFF · BMP | ✅ | ✅ |
| | HEIC | ✅ | |
| | PDF | ✅ | ✅ |
| | Remove BG (배경 투명 PNG) | ✅ *(macOS 14 이상)* | |
| 동영상 (mp4, mov, m4v) | GIF *(앞 10초, 480px)* | ✅ | ✅ |
| 문서 (txt, md, rtf, html) | PDF | ✅ | txt · md |
| 워드 · 한글 (doc, docx, odt, rtf, hwp) | PDF · DOCX · TXT | ✅ *([LibreOffice](https://www.libreoffice.org) 필요)* | ✅ *(LibreOffice 필요)* |
| 엑셀 (xls, xlsx, ods, csv) | PDF · XLSX · CSV | ✅ *(LibreOffice 필요)* | ✅ *(LibreOffice 필요)* |
| 파워포인트 (ppt, pptx, odp) | PDF · PPTX | ✅ *(LibreOffice 필요)* | ✅ *(LibreOffice 필요)* |
| PDF | DOCX | ✅ *(LibreOffice 필요)* | ✅ *(LibreOffice 필요)* |
| | PNG *(모든 페이지)* · TXT | ✅ | |
| | MuseScore 악보 (`.mscz`) | ✅ *([Audiveris](https://github.com/Audiveris/audiveris/releases) + MuseScore 필요)* | ✅ *(Audiveris + MuseScore 필요)* |
| MuseScore 악보 (`.mscz`) | PDF | ✅ *(MuseScore 필요)* | ✅ *(MuseScore 필요)* |

> 윈도우에서는 파일이 캐릭터에 직접 닿았을 때 원이 떠요.
> 한글(HWP)은 옛 HWP 97 파일만 열려요 (LibreOffice 한계). PDF → 악보는 인쇄된 악보를 인식하는 기능이라 손글씨는 안 되고, 결과를 한 번 확인해 주세요.
> macOS: PDF → 악보 변환은 읽지 못하는 페이지를 건너뛰고 나머지를 악보 하나로 합쳐요. Audiveris를 소스로 빌드했다면 `app/build/install/app` 폴더를 `~/Applications/Audiveris`로 복사하면 돼요.

---

## 🛠️ 직접 빌드하기

<details>
<summary><b>🍎 macOS</b></summary>

<br>

**필요:** Xcode Command Line Tools (`xcode-select --install`)

```bash
cd PetQuest-Mak
./build.sh
open build/PetQuest.app
```

</details>

<details>
<summary><b>🪟 Windows — 윈도우에서</b></summary>

<br>

**필요:** [Rust](https://rustup.rs) (stable). 설치 파일까지 만들려면 [Inno Setup 6](https://jrsoftware.org/isdl.php)

```powershell
cd PetQuest-Windows
cargo build --release
# → target\release\PetQuest.exe

# 설치 파일 (선택)
powershell -ExecutionPolicy Bypass -File build.ps1
# → dist\PetQuest-Setup-1.0.0.exe
```

</details>

<details>
<summary><b>🔁 Windows — 맥에서 크로스 컴파일</b></summary>

<br>

```bash
brew install mingw-w64
rustup target add x86_64-pc-windows-gnu

cd PetQuest-Windows
./build-windows.sh
# → dist/PetQuest.exe
```

</details>

### 🧪 테스트

캐릭터 행동과 Aseprite 변환기는 운영체제와 상관없이 돌아가서, macOS·Linux에서도 테스트할 수 있어요.

```bash
cd PetQuest-Windows
cargo test
```

---

## 🧩 확장 기능 (DLC)

두 앱 모두 본체 코드를 건드리지 않고 기능을 꽂아 넣는 구조예요.

- **코드** — `DLC/` 폴더에 파일(macOS는 `*.swift`, Windows는 `*.rs`)을 넣으면 빌드할 때 자동으로 들어가요. 파일을 지우면 그 기능만 빠지고 나머지는 그대로 빌드돼요.
- **그림** — 추가 캐릭터와 그림은 `DLC/`에 낱개 파일로 두거나, 암호화된 `dlc.pak` 하나(AES-256-GCM)로 묶을 수 있어요. 낱개 파일이 묶음보다 먼저 쓰여서 개발할 때 편해요.

이 저장소에는 기본 캐릭터만 들어 있어요.

---

## 📁 프로젝트 구조

```
.
├── PetQuest-Mak/              # macOS 앱 (Swift + AppKit)
│   ├── Sources/
│   │   ├── main.swift         # 앱, 캐릭터 행동, 창, 메뉴
│   │   ├── Importer.swift     # Aseprite → PetQuest 그림 변환
│   │   ├── Converter.swift    # 파일 변환기 + 원 메뉴
│   │   ├── Lang.swift         # 메뉴 언어 (한/영/중/일)
│   │   └── DLCPack.swift      # 암호화된 그림 묶음 읽기
│   ├── Resources/             # 기본 캐릭터 + 앱 아이콘
│   ├── characters/            # 여기에 캐릭터 파일 넣기 (직접 빌드 시)
│   ├── art/                   # 기본 캐릭터 원본 (.aseprite)
│   ├── tools/                 # 보조 스크립트
│   └── build.sh
│
└── PetQuest-Windows/          # Windows 앱 (Rust + Win32 + Direct2D)
    ├── src/
    │   ├── app.rs             # 앱 루프, 메뉴, 캐릭터 관리
    │   ├── pet.rs             # 캐릭터 두뇌 (상태 기계 + 물리)
    │   ├── pet_window.rs      # 캐릭터마다 투명 창 하나
    │   ├── render.rs          # Direct2D 그리기
    │   ├── window_scan.rs     # 다른 창 · 모니터 · 타자 감지
    │   ├── aseprite.rs        # .aseprite 파일 직접 해석
    │   ├── importer.rs        # 그림 변환 (macOS와 같은 결과)
    │   ├── convert*.rs        # 파일 변환기 (GIF·PDF 만들기, WIC, Media Foundation)
    │   ├── ring.rs            # 원 메뉴 + 끌어다 놓기
    │   ├── lang.rs            # 메뉴 언어 (한/영/중/일)
    │   └── ...
    ├── characters/            # 여기에 캐릭터 파일 넣기 (직접 빌드 시)
    ├── assets/                # 기본 캐릭터 + 아이콘
    ├── installer/             # Inno Setup 스크립트
    ├── tests/fixtures/
    └── build-windows.sh / build.ps1
```

---

## ⚙️ 기술 스택

| | macOS | Windows |
|---|---|---|
| 언어 | Swift | Rust (2021) |
| UI · 창 | AppKit | Win32 ([`windows-rs`](https://github.com/microsoft/windows-rs)) |
| 그리기 | Core Graphics (`NSView`) | Direct2D + 레이어드 창 |
| 암호화 | CryptoKit | `aes-gcm` |
| 배포 | `.app` 번들 | `.exe` 하나 + Inno Setup 설치 파일 |

Electron, WebView, .NET 런타임 없이 만들었어요.

---

## 🩺 문제 해결

| | macOS | Windows |
|---|---|---|
| 로그 파일 | `~/Library/Logs/PetQuest.log` | `%LOCALAPPDATA%\PetQuest\log.txt` |
| 캐릭터 폴더 | `~/Library/Application Support/PetQuest/Characters` | `PetQuest.exe` 옆 `characters\` |

버그를 찾으셨다면 로그를 첨부해서 [이슈](../../issues)를 남겨 주세요.

---

## 🤝 기여하기

이슈와 풀 리퀘스트 환영해요!
새 기능을 넣는다면 본체가 작게 유지되도록 `DLC/` 확장으로 만들어 주시면 좋아요.

## 📄 라이선스

정해지는 대로 추가할 예정이에요.

<div align="center">
<br>
💗 그리고 아주 많은 픽셀로 만들었어요.
</div>
