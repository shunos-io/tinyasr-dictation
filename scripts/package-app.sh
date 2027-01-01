#!/usr/bin/env zsh
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
MODELS_DIR="${TINYASR_MODELS_DIR:-${PROJECT_DIR}/models}"
SIGN_ID="${CODESIGN_IDENTIFIER:-com.tinyasr.dictation}"
APP_NAME="tinyasr-dictation.app"
DIST_DIR="${PROJECT_DIR}/dist"
APP_DIR="${DIST_DIR}/${APP_NAME}"
INSTALL_DIR="/Applications/${APP_NAME}"
DO_INSTALL=false

for arg in "$@"; do
  case "${arg}" in
    --install)
      DO_INSTALL=true
      ;;
    -h|--help)
      echo "Usage: ./scripts/package-app.sh [--install]"
      exit 0
      ;;
    *)
      echo "[package-app] unknown argument: ${arg}" >&2
      exit 1
      ;;
  esac
done

cd "${PROJECT_DIR}"

if [[ ! -f "${MODELS_DIR}/zh.tzf" || ! -f "${MODELS_DIR}/silero_vad.onnx" ]]; then
  echo "[package-app] error: models missing in ${MODELS_DIR}. Run ./scripts/fetch-models.sh first." >&2
  exit 1
fi

"${SCRIPT_DIR}/rebuild.sh"

VERSION="$(awk -F'"' '/^version = / {print $2; exit}' "${PROJECT_DIR}/Cargo.toml")"
if [[ -z "${VERSION}" ]]; then
  VERSION="0.1.0"
fi

echo "[package-app] assembling ${APP_DIR} (v${VERSION})..."
rm -rf "${APP_DIR}"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources/models"

cp "${PROJECT_DIR}/target/release/tinyasr-dictation" "${APP_DIR}/Contents/MacOS/tinyasr-dictation"
chmod +x "${APP_DIR}/Contents/MacOS/tinyasr-dictation"

cp "${MODELS_DIR}/zh.tzf" "${APP_DIR}/Contents/Resources/models/zh.tzf"
for extra_model in "ja.tzf" "en-es-it-pt.tzf" "tinypar.tpar"; do
  if [[ -f "${MODELS_DIR}/${extra_model}" ]]; then
    cp "${MODELS_DIR}/${extra_model}" "${APP_DIR}/Contents/Resources/models/${extra_model}"
  fi
done
cp "${MODELS_DIR}/silero_vad.onnx" "${APP_DIR}/Contents/Resources/models/silero_vad.onnx"

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>tinyasr-dictation</string>
  <key>CFBundleDisplayName</key>
  <string>TinyASR Dictation</string>
  <key>CFBundleExecutable</key>
  <string>tinyasr-dictation</string>
  <key>CFBundleIdentifier</key>
  <string>${SIGN_ID}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>14.0</string>
  <key>LSUIElement</key>
  <true/>
  <key>NSMicrophoneUsageDescription</key>
  <string>Fn キー押下中の音声をローカルで文字起こしするためにマイクを使用します。音声は外部に送信されません。</string>
</dict>
</plist>
EOF

IDENTITY="${CODESIGN_IDENTITY:-}"
if [[ -z "${IDENTITY}" ]]; then
  IDENTITY="$(security find-identity -v -p codesigning 2>/dev/null \
    | awk -F'"' '/Apple Development:/ {print $1}' \
    | awk '{print $2}' \
    | head -n 1 || true)"
fi

if [[ -n "${IDENTITY}" ]]; then
  echo "[package-app] signing ${APP_DIR} with identifier=${SIGN_ID}..."
  codesign --force --sign "${IDENTITY}" --identifier "${SIGN_ID}" "${APP_DIR}"
  echo "[package-app] verifying signature..."
  codesign --verify --verbose=2 "${APP_DIR}"
  codesign -dv "${APP_DIR}" 2>&1 | grep -E "Identifier=|Signature=|Authority=|TeamIdentifier=" || true
else
  echo "[package-app] warning: no 'Apple Development:' signing identity found; skipping codesign." >&2
fi

if [[ "${DO_INSTALL}" == "true" ]]; then
  echo "[package-app] installing to ${INSTALL_DIR}..."
  rm -rf "${INSTALL_DIR}"
  ditto "${APP_DIR}" "${INSTALL_DIR}"
  codesign --verify --verbose=2 "${INSTALL_DIR}"
fi

echo "[package-app] done"
