import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { svelteTesting } from "@testing-library/svelte/vite";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: fileURLToPath(new URL(".", import.meta.url)),
  plugins: [svelte(), svelteTesting()],
  server: { port: 1430, strictPort: true },
  clearScreen: false,
  build: { outDir: "dist" },
  test: {
    environment: "happy-dom",
    css: { include: [/\.css\?raw$/] },
    include: ["src/**/__tests__/*.test.ts"],
    setupFiles: ["src/test/setup.ts"],
  },
});
