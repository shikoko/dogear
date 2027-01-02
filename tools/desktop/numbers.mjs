// A step's commands in the real app: they run in the app that's tested, which is made up (live.mjs), with a click in the
// notebook, and with their numbers in the small box, which stays open. run.mjs runs these steps between its own.
import { execFileSync } from "node:child_process";
import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { openPlan } from "./going.mjs";
import { liveApp } from "./live.mjs";

const PLAN = `# The lamps

- Light the lamps
  Do: Make it night: \`night 22:00\`
  Do: Light them: \`lamps on\`
  Do: Count them: \`count lamps\`
`;

const powershell = (command) => execFileSync("powershell", ["-NoProfile", "-Command", command], { encoding: "utf8" }).trim();
const copied = () => powershell("Get-Clipboard");
const REFUSED = "It only works in the console.";

/** `window` is the window that's recorded: its title, and the id of its process. `project` is the folder of its notes. */
export function numberSteps({ app, press, front, until, named, project, window }) {
  const saying = { area: "Day", gpuMs: 9, runsCommands: ["night", "lamps"] };
  const live = liveApp(window.pid, saying, ({ command }) => {
    if (command.startsWith("night")) saying.area = "Night";
  });
  const plan = join(project, "plans", "lamps.md");
  const hasKeys = () => until("The small box having the keys", () => app.execute("return document.hasFocus();"));

  return {
    "runs a step's command in the app with a click in the notebook, and copies one that it refuses": async () => {
      writeFileSync(plan, PLAN);
      live.start();
      await app.goTo(".notebook");
      await openPlan(app, "The lamps");
      await app.click("button", "Start");
      await app.click(".body .command.runs", "lamps on");
      await app.waitFor(".body .command.is-worked", { text: "lamps on" });
      live.problem = REFUSED;
      await app.click(".body .command.runs", "night 22:00");
      await app.waitFor(".body .why-not", { text: `couldn't run "night 22:00": ${REFUSED} The command is copied` });
      if (copied() !== "night 22:00") throw new Error(copied());
      const asked = live.asked.map(({ command }) => command).join();
      if (asked !== "lamps on,night 22:00") throw new Error(asked);
      [live.asked, live.problem] = [[], ""];
    },
    "runs a step's commands in the app with their numbers, and stays open": async () => {
      press("%a", window.title);
      await app.goTo(".window-note .now");
      await app.waitFor(".now .command.runs", { text: "lamps on" });
      await hasKeys();
      press("12");
      await app.waitFor(".now .command.is-worked", { text: "lamps on" });
      const asked = live.asked.map(({ command }) => command).join();
      if (asked !== "night 22:00,lamps on") throw new Error(asked);
      if (!(await app.execute("return document.hasFocus();"))) throw new Error("The small box lost the keys");
    },
    "copies a command that the app refuses, or doesn't run, and gives it the keys to paste it": async () => {
      powershell("Set-Clipboard 'Something else'");
      live.problem = REFUSED;
      press("1");
      await app.waitFor(".window-note [role=alert]", { text: `couldn't run "night 22:00": ${REFUSED} The command is copied` });
      await app.waitFor(".now .command.is-copied", { text: "night 22:00" });
      await until("The app having the keys", () => front() === window.title);
      if (copied() !== "night 22:00") throw new Error(copied());
      live.problem = "";
      press("%a", window.title);
      await hasKeys();
      press("3");
      await app.waitFor(".now .command.is-copied", { text: "count lamps" });
      await until("The app having the keys", () => front() === window.title);
      if (live.asked.length !== 3) throw new Error(JSON.stringify(live.asked));
    },
    "makes a note of how the app is after a command": async () => {
      saying.area = "Day";
      press("%a", window.title);
      await hasKeys();
      press("1");
      await app.waitFor(".now .command.is-worked", { text: "night 22:00" });
      press("w");
      await app.waitFor(".window-note textarea");
      press("Too dark{ENTER}");
      const made = await until("Saving the note", () => named("Too dark", (note) => note.picture));
      const { area, gpuMs, inFront, runsCommands, ran } = made.place;
      if (area !== "Night" || runsCommands || ran) throw new Error(JSON.stringify(made, null, 2));
      // The small box had the keyboard while the app measured that.
      if (gpuMs !== 9 || inFront !== false) throw new Error(JSON.stringify(made, null, 2));
      live.stop();
      rmSync(plan);
    },
  };
}
