#!/bin/zsh
set -e
cd "$(dirname "$0")"
cargo test
cargo build --release --target x86_64-pc-windows-gnu
mkdir -p dist
cp target/x86_64-pc-windows-gnu/release/PetQuest.exe dist/PetQuest.exe
echo "완료: dist/PetQuest.exe (윈도우 PC로 옮겨서 더블클릭)"
