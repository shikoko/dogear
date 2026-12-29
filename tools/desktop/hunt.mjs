// Only on this branch: says all there is to say about a Dogear that doesn't answer.
import { existsSync } from "node:fs";
import { spawnSync } from "node:child_process";

const CDB = "C:\\Program Files (x86)\\Windows Kits\\10\\Debuggers\\x64\\cdb.exe";

const said = (what, program, args, seconds, env = {}) => {
  console.log(`---- ${what}`);
  const { stdout, stderr, error } = spawnSync(program, args, { encoding: "utf8", timeout: seconds * 1000, env: { ...process.env, ...env }, maxBuffer: 1 << 26 });
  console.log(`${stdout ?? ""}${stderr ?? ""}${error ?? ""}`);
};

export async function hunt({ processes, powershell, press, howItIs }) {
  const all = JSON.parse(processes());
  const of = (kind) => all.find((it) => it.kind === kind)?.id;
  const threads = (when) => said(`threads ${when}`, "powershell", powershell("threads.ps1", [of("Dogear"), of("browser")].join()), 60);
  threads("while it's frozen");
  const symbols = "srv*C:\\symbols*https://msdl.microsoft.com/download/symbols";
  const stacks = (what, id, command, seconds, path) =>
    existsSync(CDB) ? said(`${what} ${id}`, CDB, ["-pv", "-p", String(id), "-c", `${command};qd`], seconds, { _NT_SYMBOL_PATH: path }) : console.log("There's no cdb");
  stacks("browser, without names", of("browser"), "~0 kn 70;~* kn 12", 120, "");
  stacks("Dogear", of("Dogear"), "~* kn 60", 400, symbols);
  // Does a key bring it back?
  for (const key of ["{ESC}", "%"]) {
    press(key);
    console.log(`---- after ${key}`);
    console.log((await howItIs()).join("\n"));
  }
  threads("after the keys");
  stacks("browser, with names", of("browser"), "~0 kn 70", 900, symbols);
}
