#!/bin/bash
# Inspect the actual disk image users download. Never repair it during verification.
set -euo pipefail
shopt -s nullglob
images=(src-tauri/target/release/bundle/dmg/*.dmg)
if [[ ${#images[@]} != 1 ]]; then
  echo "Expected exactly one macOS disk image, found ${#images[@]}" >&2
  exit 1
fi

mount=$(mktemp -d)
attached=false
cleanup() {
  if [[ "$attached" == true ]]; then
    hdiutil detach "$mount"
  fi
  rmdir "$mount"
}
trap cleanup EXIT
hdiutil attach -readonly -nobrowse -mountpoint "$mount" "${images[0]}"
attached=true
apps=("$mount"/*.app)
if [[ ${#apps[@]} != 1 || ! -d "${apps[0]}" || -L "${apps[0]}" ]]; then
  echo "Expected exactly one application in the DMG" >&2
  exit 1
fi
app=${apps[0]}
codesign --verify --deep --strict --verbose=2 "$app"
executable=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$app/Contents/Info.plist")
lipo "$app/Contents/MacOS/$executable" -verify_arch arm64
echo "Verified signature and arm64 executable in ${images[0]}"
