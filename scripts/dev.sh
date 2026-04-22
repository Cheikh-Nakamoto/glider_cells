#!/usr/bin/env bash
# scripts/dev.sh — Lance le serveur Vite en mode dev (WASM déjà compilé requis)

set -e
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "⚛️  Démarrage du serveur de développement..."
echo "   → http://localhost:5173"
echo ""
echo "   Note : compile WASM d'abord si nécessaire :"
echo "   wasm-pack build wasm/ --target web --out-dir web/src/wasm --dev"
echo ""

cd "$PROJECT_ROOT/web"
npm run dev
