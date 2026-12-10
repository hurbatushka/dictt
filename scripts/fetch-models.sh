#!/usr/bin/env bash
# Downloads the tinyasr speech model and the Silero VAD into models/,
# pinned to a tinyasr commit and verified by SHA-256 (same pins as Telegram's Dictator).
set -euo pipefail
cd "$(dirname "$0")/.."
REV=58079749c5b6b7a42b5fba3a7d14f9e65af2baa1
BASE="https://raw.githubusercontent.com/dkaraush/tinyasr/$REV/models"
mkdir -p models

# Git Bash on Windows has sha256sum but not shasum
if command -v sha256sum >/dev/null; then SHA="sha256sum"; else SHA="shasum -a 256"; fi

fetch() {
  local name=$1 sum=$2
  if [ -f "models/$name" ]; then echo "models/$name: ok"; return; fi
  curl -fL --retry 3 -o "models/$name.gz" "$BASE/$name.gz"
  echo "$sum  models/$name.gz" | $SHA -c -
  gunzip -f "models/$name.gz"
}

fetch en-ru-uk.tzf 5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53
fetch silero_vad.onnx cf8770c9376f65ffb8c6667bbca0edb993d9768902b3a0200b1041bcb16adaa4
