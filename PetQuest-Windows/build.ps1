
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Force dist | Out-Null

if (Get-Command cargo -ErrorAction SilentlyContinue) {
    cargo build --release
    Copy-Item target\release\PetQuest.exe dist\PetQuest.exe -Force
} elseif (-not (Test-Path dist\PetQuest.exe)) {
    Write-Host "Rust(cargo)도 없고 dist\PetQuest.exe도 없어요. https://rustup.rs 에서 Rust를 설치해 주세요."
    exit 1
}

$iscc = @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) {
    Write-Host "dist\PetQuest.exe는 준비됐어요. 설치 파일까지 만들려면 Inno Setup 6을 설치해 주세요: https://jrsoftware.org/isdl.php"
    exit 0
}
& $iscc installer\petquest.iss
Write-Host "완료: dist 폴더에 PetQuest.exe와 PetQuest-Setup 설치 파일이 있어요."
