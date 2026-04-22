import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  server: {
    headers: {
      // Requis pour SharedArrayBuffer (Web Workers WASM multi-thread)
      "Cross-Origin-Opener-Policy":   "same-origin",
      "Cross-Origin-Embedder-Policy": "require-corp",
    },
  },
  optimizeDeps: {
    exclude: ["glider-evolution-wasm"],  // Ne pas bundler le .wasm
  },
});
