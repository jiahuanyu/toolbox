#!/usr/bin/env bash
set -euo pipefail

TARGET_TRIPLE="${1:-x86_64-unknown-linux-gnu}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONVERTER="$ROOT/converter"
TESSDATA="$CONVERTER/resources/tessdata"
BINARIES="$ROOT/src-tauri/binaries"
PYTHON="python"
if [[ -x "$CONVERTER/.venv/bin/python" ]]; then
  PYTHON="$CONVERTER/.venv/bin/python"
fi

mkdir -p "$TESSDATA" "$BINARIES"

download_model() {
  local name="$1"
  local expected="$2"
  local path="$TESSDATA/$name"
  if [[ ! -f "$path" ]]; then
    curl --fail --location \
      "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0/$name" \
      --output "$path"
  fi
  echo "$expected  $path" | sha256sum --check
}

download_model "eng.traineddata" \
  "7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2"
download_model "chi_sim.traineddata" \
  "a5fcb6f0db1e1d6d8522f39db4e848f05984669172e584e8d76b6b3141e1f730"

"$PYTHON" -m pip install --disable-pip-version-check -r "$CONVERTER/requirements.lock"
(
  cd "$CONVERTER"
  "$PYTHON" -m PyInstaller --noconfirm --clean toolbox-converter.spec
)
cp "$CONVERTER/dist/toolbox-converter" \
  "$BINARIES/toolbox-converter-$TARGET_TRIPLE"
chmod +x "$BINARIES/toolbox-converter-$TARGET_TRIPLE"
echo "Sidecar ready: $BINARIES/toolbox-converter-$TARGET_TRIPLE"
