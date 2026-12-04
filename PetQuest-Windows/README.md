# PetQuest 윈도우 버전

바탕화면을 돌아다니는 캐릭터. 맥 버전(PetQuest-Mak)과 같은 캐릭터 파일·같은 움직임.
Rust + windows-rs + Direct2D, 설치 파일은 Inno Setup.

## 바로 테스트하기 (설치 없이)

1. `dist/PetQuest.exe`를 윈도우 PC로 옮긴다
2. 더블클릭
3. 파란 "Windows의 PC 보호" 창이 뜨면 **추가 정보 → 실행** (코드 서명이 없어서 처음 한 번 뜸)
4. 작업표시줄 오른쪽 아래(^ 안쪽)의 PetQuest 아이콘 → 메뉴 / 캐릭터 우클릭 → 메뉴

끄기: 트레이 아이콘이나 캐릭터 우클릭 → **종료**

## 만들기

**맥에서 exe 만들기** (처음 한 번: `brew install mingw-w64`, `rustup target add x86_64-pc-windows-gnu`)
```bash
./build-windows.sh
```
→ 테스트 실행 후 `dist/PetQuest.exe`

**윈도우에서 설치 파일 만들기** ([Inno Setup 6](https://jrsoftware.org/isdl.php) 필요)
```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```
→ `dist/PetQuest-Setup-1.0.0.exe`. Rust가 없으면 맥에서 만든 `dist/PetQuest.exe`를 그대로 넣는다.

## 캐릭터 추가

- 폴더: 이 폴더의 `characters\` (`dist\PetQuest.exe`로 켤 때). exe를 다른 곳에 두면 exe 옆에 `characters` 폴더가 생김. 설치했으면 설치 폴더의 `characters`. 메뉴 → 내 캐릭터 → 캐릭터 폴더 열기
- `.aseprite` 파일을 넣기만 하면 몇 초 안에 자동으로 추가됨 (Aseprite 앱 없어도 됨 — 파일을 직접 읽음)
- 맥의 `characters/`에 있는 `이름.png` + `이름.json`을 그대로 넣어도 바로 추가됨
- 메뉴 → 내 캐릭터 → 가져오기…: `.aseprite`, Aseprite 시트 `.json`, 앱 형식 `.json` 중 하나. 이름은 파일 이름
- 필요한 태그: `Walk_Left`, `Walk_Right`, `Front_Idle`, `Fall_Down`

## 문제가 생기면

- 로그: `%LOCALAPPDATA%\PetQuest\log.txt`
- 자동 실행 위치: 레지스트리 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 의 `PetQuest`
- 설치 위치: `%LOCALAPPDATA%\Programs\PetQuest` (관리자 권한 없이 설치)

## 윈도우 테스트 확인 목록

**1. 기본**
- [ ] 켜면 main이 화면 위에서 떨어져 작업표시줄 위에 선다 (떠 있거나 파묻히지 않음)
- [ ] 걷기·숨쉬기가 끊기지 않고, 투명한 부분을 누르면 뒤 창이 눌린다
- [ ] 트레이 아이콘이 보이고, 메뉴 → 종료로 꺼진다
- [ ] 두 번 켜도 하나만 뜬다

**2. 마우스**
- [ ] 클릭 → 쓰다듬기 + 하트 / 잡으면 목덜미 들림 / 던지면 날아가고 벽에 철썩
- [ ] 높이 들었다 놓으면 넘어짐 → 어지러움 → 일어나기, 낮게 놓으면 그냥 착지
- [ ] 캐릭터를 눌러도 쓰던 창의 포커스(입력 중인 글자)가 빠지지 않는다

**3. 창**
- [ ] 창 위로 던지면 창 위에 서고, 창을 움직이면 따라간다, 창을 닫으면 떨어진다
- [ ] 창 위에서 앉기 → 창 모서리에 걸터앉는다
- [ ] 메뉴 → 창에 매달리기 / 끌어다 창 아랫변에 손을 대고 놓기 → 매달림, 클릭하면 손 놓음

**4. 메뉴**
- [ ] 점프, 앉기/일어나기(메뉴로 앉히면 클릭할 때까지 안 일어남), 우클릭 메뉴가 떠 있는 동안 멈춤
- [ ] 캐릭터 변경, 친구 추가, 들어가기(이 캐릭터만 / 빼고 다 / 친구들)
- [ ] 내 캐릭터: 폴더 열기, 가져오기, 지우기
- [ ] 자동 실행 켜고 재부팅 → 자동으로 켜짐, 끄면 안 켜짐

**5. 화면**
- [ ] 화면 배율 100% / 150%에서 크기가 자연스럽다
- [ ] 모니터 두 대: 다른 모니터로 던져도 그 모니터 바닥에 선다
- [ ] 작업표시줄을 위·옆으로 옮겨도 바닥이 맞다

**6. 설치 파일**
- [ ] 관리자 권한 없이 설치된다, 시작 메뉴에 PetQuest가 생긴다
- [ ] "윈도우 시작할 때 자동 실행" 선택이 동작한다
- [ ] 제거하면 자동 실행 등록도 지워지고, 설치 폴더의 `characters`(넣은 캐릭터)는 남는다
