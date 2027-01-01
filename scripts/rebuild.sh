#!/usr/bin/env zsh
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
BIN_PATH="${PROJECT_DIR}/target/release/tinyasr-dictation"
SIGN_ID="${CODESIGN_IDENTIFIER:-com.tinyasr.dictation}"

cd "${PROJECT_DIR}"

echo "[rebuild] building tinyasr-dictation (release)..."
cargo build --release

if [[ ! -f "${BIN_PATH}" ]]; then
  echo "[rebuild] error: binary not found at ${BIN_PATH}" >&2
  exit 1
fi

IDENTITY="${CODESIGN_IDENTITY:-}"
if [[ -z "${IDENTITY}" ]]; then
  IDENTITY="$(security find-identity -v -p codesigning 2>/dev/null \
    | awk -F'"' '/Apple Development:/ {print $1}' \
    | awk '{print $2}' \
    | head -n 1 || true)"
fi

if [[ -z "${IDENTITY}" ]]; then
  echo "[rebuild] warning: no 'Apple Development:' signing identity found; skipping codesign." >&2
  echo "  Set CODESIGN_IDENTITY explicitly if you want a stable TCC permission identity." >&2
  exit 0
fi

echo "[rebuild] signing ${BIN_PATH} with identifier=${SIGN_ID}..."
codesign --force --sign "${IDENTITY}" --identifier "${SIGN_ID}" "${BIN_PATH}"

echo "[rebuild] verifying signature..."
codesign --verify --verbose=2 "${BIN_PATH}"
codesign -dv "${BIN_PATH}" 2>&1 | grep -E "Identifier=|Signature=|Authority=|TeamIdentifier=" || true

echo "[rebuild] done"
