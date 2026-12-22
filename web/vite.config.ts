import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { readFileSync } from "node:fs";
import { defineConfig } from "vite";

const version = /^version\s*=\s*"(.+?)"/m.exec(readFileSync("../Cargo.toml", "utf8"))![1];

// Nombres fijos: el resultado queda en ../ui (junto a icons/) y cargo lo mete adentro del .exe con rust-embed.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  define: { __APP_VERSION__: JSON.stringify(version) },
  build: {
    outDir: "../ui",
    emptyOutDir: false,
    target: "chrome120",
    modulePreload: false,
    rollupOptions: { output: { entryFileNames: "app.js", assetFileNames: "app[extname]", codeSplitting: false } },
  },
});
