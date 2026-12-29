// Measures how long the small box takes over an app, with as many notes and plans as a real project has.
import { execFileSync, spawn } from "node:child_process";
import { mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { makeNotes } from "./data.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const binary = resolve(process.argv[2]);
const pictures = resolve("measured");
mkdirSync(pictures, { recursive: true });
const root = mkdtempSync(join(tmpdir(), "dogear-measure-"));
makeNotes(root);
const script = (name, ...args) => ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", join(here, name), ...args];
const app = spawn("powershell", script("../desktop/window.ps1", "-Title", "Game"), { stdio: "inherit" });
await new Promise((done) => setTimeout(done, 4000));
const dogear = spawn(binary, [], { env: { ...process.env, DOGEAR_HOME: root }, stdio: "inherit" });
await new Promise((done) => setTimeout(done, 9000));
try {
  console.log(execFileSync("powershell", script("watch.ps1", "-Pictures", pictures), { encoding: "utf8" }));
} finally {
  dogear.kill();
  app.kill();
}
process.exit(0);
