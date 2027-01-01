#!/usr/bin/env zsh
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
MODELS_DIR="${TINYASR_MODELS_DIR:-${PROJECT_DIR}/models}"
BASE_URL="https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models"

mkdir -p "${MODELS_DIR}"

fetch_and_extract() {
  local name="$1"
  local gz_path="${MODELS_DIR}/${name}.gz"
  local out_path="${MODELS_DIR}/${name}"
  if [[ -f "${out_path}" ]]; then
    echo "[fetch-models] already exists: ${out_path}"
    return 0
  fi
  echo "[fetch-models] downloading ${name}.gz..."
  curl -fL "${BASE_URL}/${name}.gz" -o "${gz_path}"
  echo "[fetch-models] extracting ${name}..."
  gunzip -f "${gz_path}"
}

fetch_and_extract "zh.tzf"
fetch_and_extract "ja.tzf"
fetch_and_extract "en-es-it-pt.tzf"
fetch_and_extract "silero_vad.onnx"
fetch_and_extract "tinypar.tpar"

echo "[fetch-models] done: ${MODELS_DIR}"
ls -lh "${MODELS_DIR}"
