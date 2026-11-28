import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

import { version } from "./package.json" with { type: "json" };

// Tauri expects a fixed port and must not clear its own console output.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // The app's version where the UI shows it (the onboarding), from one place.
  define: { __APP_VERSION__: JSON.stringify(version) },
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  envPrefix: ["VITE_", "TAURI_ENV_"],
  build: { target: "es2022", sourcemap: false },
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./src/test/setup.ts"],
    css: false,
    // Most tests render the whole app; on a busy machine they pass 5 s.
    testTimeout: 20_000,
  },
});
