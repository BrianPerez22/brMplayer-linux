#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WEB_DIR="${BRM_WEB_DIR:-$ROOT/../brMplayer-web}"

if [ ! -d "$WEB_DIR" ]; then
  echo "No se encontró brMplayer-web en: $WEB_DIR"
  echo "Define BRM_WEB_DIR=/ruta/a/brMplayer-web o clónalo junto a este repo."
  exit 1
fi

echo "[sync-ui] Compilando UI estática (desktop-local) desde $WEB_DIR…"
npm --prefix "$WEB_DIR" run build:desktop

echo "[sync-ui] Copiando out-desktop/ -> ui/…"
rm -rf "$ROOT/ui"/*
cp -r "$WEB_DIR/out-desktop/"* "$ROOT/ui/"
touch "$ROOT/ui/.gitkeep"
echo "[sync-ui] UI sincronizada correctamente."
