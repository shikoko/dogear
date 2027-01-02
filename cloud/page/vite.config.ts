// Dogear's page for an iPhone, from src/phone. The cloud copy's server carries it (cloud/vite.config.ts):
//   npm run phone:build
import { fileURLToPath } from "node:url";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url));

/** There's no mouse on an iPhone. What you tapped would go on looking as if one was over it, so it looks like that only
 *  while your finger is on it. */
const pressed = (): Plugin => ({
  name: "dogear-pressed",
  enforce: "pre",
  transform: (code, id) => (id.endsWith(".css") ? { code: code.replaceAll(":hover", ":active"), map: null } : null),
});

export default defineConfig({
  root: here("../../src/phone"),
  // Where the server has it (cloud/src/page.ts).
  base: "/phone/",
  publicDir: false,
  plugins: [react(), pressed()],
  resolve: {
    alias: {
      // The notebook's parts ask the app on the PC for things. Here there's none.
      "@tauri-apps/api/core": here("../../src/phone/tauri.ts"),
      "@tauri-apps/api/event": here("../../src/phone/events.ts"),
    },
  },
  build: {
    outDir: here("./dist"),
    emptyOutDir: true,
    assetsDir: "a",
    // Nothing is in the page itself, as the server only lets it have what comes from there.
    assetsInlineLimit: 0,
    // The iPhones that can have a page's own key on the Home Screen.
    target: "safari17",
    modulePreload: { polyfill: false },
  },
});
