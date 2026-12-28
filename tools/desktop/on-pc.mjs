// What an AI is told about this PC, by the real app: a made-up app that runs (live.mjs), and git in its folder. run.mjs runs
// these steps between its own.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { startAi } from "./ai.mjs";
import { liveApp } from "./live.mjs";

const VERSION = "0.4.12";

/** `pid` is the process of the window that's recorded, `notes` is Dogear's folder, and `code` is one to make. */
export function onPcSteps({ until, binary, notes, pid, code }) {
  const git = (...what) => execFileSync("git", what, { cwd: code, encoding: "utf8" }).trim();

  return {
    fromAi: {
      "tells an AI which version ran last, and how git is in its folder": async () => {
        mkdirSync(code);
        git("init", "--quiet", "--initial-branch=rain");
        writeFileSync(join(code, "lamps.txt"), "a secret");
        const live = liveApp(pid, { version: VERSION, folder: code });
        live.start();
        const ai = await startAi(binary, notes);
        const read = () => ai.use("read_pc", { project: "Lantern" });
        const words = await until("Seeing the app run", async () => {
          const words = await read();
          return words.includes(VERSION) && words;
        }, 40);
        for (const part of ["read just now", "Branch: `rain`", "- lamps.txt (new)"]) {
          if (!words.includes(part)) throw new Error(`It doesn't say "${part}":\n${words}`);
        }
        if (words.includes("secret")) throw new Error(`It says what's in a file:\n${words}`);
        live.stop();
        // It knows that too once the app is closed.
        if (!(await read()).includes(VERSION)) throw new Error(await read());
        await ai.stop();
      },
    },
    /** The folder that was chosen for the commands only looks like it has git in it (commands.mjs). */
    addGit: () => execFileSync("git", ["init", "--quiet"], { cwd: join(notes, "code") }),
    /** Once a project is copied to the cloud, Dogear reads it by itself, in the folder that was chosen. */
    async isReadByItself() {
      const file = join(notes, ".pc.json");
      const read = () => existsSync(file) && JSON.parse(readFileSync(file, "utf8")).Lantern;
      const pc = await until("Reading git for the cloud copy", () => read()?.at && read(), 40);
      if (pc.git?.branch !== "feature/hinges" || !pc.git.files.includes("count.mjs (new)")) throw new Error(JSON.stringify(pc));
    },
  };
}
