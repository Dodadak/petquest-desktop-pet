#!/bin/zsh
set -e
cd "$(dirname "$0")"

APP=${APP:-build/PetQuest.app}
DLC_PAK=${DLC_PAK:-DLC/dlc.pak}
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp Resources/*.png Resources/*.json Resources/AppIcon.icns "$APP/Contents/Resources/"
[ -f "$DLC_PAK" ] && cp "$DLC_PAK" "$APP/Contents/Resources/dlc.pak"

FLAGS=()
DLC_CODE=()
for pair in CatActions:CAT_ACTIONS CatInteractions:CAT_INTERACTIONS CatBall:CAT_BALL; do
    name=${pair%%:*} flag=${pair##*:}
    if [ -f "DLC/$name.swift" ] && { [ -z "$PETQUEST_DLC" ] || [[ " $PETQUEST_DLC " == *" $name "* ]]; }; then
        FLAGS+=(-D $flag)
        DLC_CODE+=(DLC/$name.swift)
    fi
done
swiftc -O -swift-version 5 "${FLAGS[@]}" Sources/*.swift "${DLC_CODE[@]}" -o "$APP/Contents/MacOS/PetQuest"

cat > "$APP/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>PetQuest</string>
    <key>CFBundleIconFile</key><string>AppIcon</string>
    <key>CFBundleDisplayName</key><string>PetQuest: Desktop Odyssey</string>
    <key>CFBundleIdentifier</key><string>com.roan.petquest</string>
    <key>CFBundleExecutable</key><string>PetQuest</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>LSUIElement</key><true/>
    <key>PetQuestCharactersFolder</key><string>__CHARACTERS__</string>
    <key>PetQuestDLCFolder</key><string>__DLC__</string>
</dict>
</plist>
EOF

if [ -n "$RELEASE" ]; then
    sed -i '' '/__CHARACTERS__/d; /__DLC__/d' "$APP/Contents/Info.plist"
else
    mkdir -p characters
    sed -i '' "s#__CHARACTERS__#$PWD/characters#; s#__DLC__#$PWD/DLC#" "$APP/Contents/Info.plist"
fi

touch "$APP"
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$APP" 2>/dev/null || true

echo "빌드 완료: $APP"
