// The cloud copy's server, built into cloud/dist for Dogear to carry and put in your Cloudflare account:
//   npm run cloud:build
// Dogear's own code in it is built first, from src-tauri/cloud, and the page for an iPhone, from src/phone.
import { execFileSync } from "node:child_process";
import { copyFileSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { extname } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url));

const TYPES: Record<string, string> = {
  ".css": "text/css; charset=utf-8",
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".woff2": "font/woff2",
};

/** The page for an iPhone, as it was built, for src/page.ts. */
function phonePage(): string {
  const at = here("./page/dist/");
  const names = readdirSync(at, { recursive: true, encoding: "utf8" }).filter((name) => extname(name));
  const files = names.map((name) => {
    const type = TYPES[extname(name)];
    if (!type) throw new Error(`${name} is of a kind that the server can't send.`);
    const its = readFileSync(at + name);
    return [name.replaceAll("\\", "/"), /^text|svg/.test(type) ? { type, text: its.toString() } : { type, bytes: its.toString("base64") }];
  });
  return `export const files = ${JSON.stringify(Object.fromEntries(files))};`;
}

const PAGE = "virtual:page";

export default defineConfig({
  root: here("."),
  publicDir: false,
  build: {
    outDir: here("./dist"),
    emptyOutDir: true,
    target: "es2024",
    lib: { entry: here("./src/index.ts"), formats: ["es"], fileName: () => "server.js" },
    rolldownOptions: { external: [/^cloudflare:/, /\.wasm$/] },
  },
  plugins: [
    {
      name: "dogear-phone-page",
      resolveId: (id) => (id === PAGE ? `\0${PAGE}` : undefined),
      load: (id) => (id === `\0${PAGE}` ? phonePage() : undefined),
    },
    {
      name: "dogear-wasm",
      // Cloudflare takes it as a file of its own, beside the server.
      resolveId: (id) => (id.endsWith("/dogear.wasm") ? { id: "./dogear.wasm", external: true } : undefined),
      closeBundle: () => {
        copyFileSync(here("../src-tauri/target/wasm32-wasip1/release/dogear-cloud.wasm"), here("./dist/dogear.wasm"));
        // When its code was committed, which tells an older server from a newer one (src-tauri/copy/src/version.rs).
        writeFileSync(here("./dist/made.txt"), execFileSync("git", ["log", "-1", "--format=%ct"], { cwd: here(".") }));
      },
    },
  ],
});
