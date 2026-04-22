#!/usr/bin/env bash
# scripts/build_web.sh — Compile Rust→WASM puis le frontend React

set -e

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_ROOT"

echo "🦀 Compilation Rust → WASM..."
wasm-pack build wasm/ \
    --target web \
    --out-dir web/src/wasm \
    --release

echo "📦 Installation des dépendances npm..."
cd web && npm install

echo "⚛️  Build frontend React..."
npm run build

echo ""
echo "✅ Dist disponible dans web/dist/"
echo "   → Déploiement : copier web/dist/ sur tout hébergeur statique"
echo ""
echo "  Rappel nginx (si WASM multi-thread) :"
echo '  add_header Cross-Origin-Opener-Policy "same-origin";'
echo '  add_header Cross-Origin-Embedder-Policy "require-corp";'
