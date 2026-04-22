#!/usr/bin/env bash
# scripts/dev_wasm.sh — Compile le WASM en mode debug puis lance Vite

set -e
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_ROOT"

echo "🦀 Compilation WASM (mode dev)..."
wasm-pack build wasm/ \
    --target web \
    --out-dir web/src/wasm \
    --dev

echo "⚛️  Démarrage du serveur Vite..."
cd web && npm run dev
