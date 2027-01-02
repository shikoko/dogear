// Pictures of a step in the real app: from the notebook and with P in the small box. The app is in front for each, and then
// Dogear has the keys again. run.mjs runs these steps between its own.
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { startAi } from "./ai.mjs";
import { openPlan } from "./going.mjs";
import { liveApp } from "./live.mjs";

const PLAN = `# The square

- Compare the square with rain and without
  Do: Make it rain
  Picture:
  Do: Stop the rain
  Picture:
`;

/** `window` is the window that's recorded: its title, and the id of its process. `project` is the folder of its notes. */
export function pictureSteps({ app, ask, press, place, front, until, binary, notes, project, window }) {
  const { title } = window;
  // It measured itself while Dogear had the keys, until it says that it has them.
  const saying = { gpuMs: 9, longestFrameMs: 330, inFront: false };
  const live = liveApp(window.pid, saying);
  const plan = join(project, "plans", "square.md");
  const folder = join(project, "plans", "square.pictures");
  const inFolder = (end) => (existsSync(folder) ? readdirSync(folder) : []).filter((name) => name.endsWith(end)).sort();
  const kept = async () => Object.values((await ask("plans")).find((it) => it.name === "square").pictures).flat();

  /** Asks for a picture, and waits for it. The app has the keys then, and Dogear's window, which has this title, after it. */
  async function take(count, asks, back) {
    await asks();
    await until("The app having the keys", () => app.execute("return !document.hasFocus();"));
    await until("Taking the picture", async () => (await kept()).length === count);
    await until("Dogear having them again", async () => (await app.execute("return document.hasFocus();")) && front() === back);
  }

  return {
    "takes a picture of the app for a step, from the notebook": async () => {
      live.start();
      writeFileSync(plan, PLAN);
      await app.goTo(".notebook");
      await openPlan(app, "The square");
      await app.click("button", "Start");
      await app.waitFor(".places .there", { text: "Take picture" });
      place("-Front");
      await until("Dogear being in front", () => front() === "Dogear");
      // The other one's words are only "Take picture", without a P after them.
      await take(1, () => app.click(".places .there[aria-keyshortcuts=P]"), "Dogear");
      await app.waitFor("figcaption", { text: "Make it rain" });
      await until("Showing the picture", () => app.execute("return document.querySelector('figure img').naturalWidth > 100;"));
      const [{ performance }] = await kept();
      if (performance.gpuMs !== 9 || performance.inFront !== false) throw new Error(JSON.stringify(performance));
      // It's the whole window, and nothing else.
      const [left, top, right, bottom] = place("-Title", title).split(",").map(Number);
      const png = readFileSync(join(folder, inFolder(".png")[0]));
      const [width, height] = [png.readUInt32BE(16), png.readUInt32BE(20)];
      if (Math.abs(width - (right - left)) > 20 || Math.abs(height - (bottom - top)) > 20) {
        throw new Error(JSON.stringify({ width, height, left, top, right, bottom }));
      }
    },
    "takes the next one with P in the small box, and shows both there": async () => {
      Object.assign(saying, { gpuMs: 12, longestFrameMs: 20, inFront: true });
      press("%a", title);
      await app.goTo(".window-note .now");
      await app.waitFor(".now .command.is-worked", { text: "1 Take picture" });
      await until("The small box having the keys", () => app.execute("return document.hasFocus();"));
      await take(2, () => press("p"), "Dogear note");
      await until("Showing both", () => app.execute("return [...document.querySelectorAll('.small-shot img')].filter((it) => it.naturalWidth > 100).length === 2;"));
      if ((await kept()).map(({ words }) => words).join() !== "Make it rain,Stop the rain") throw new Error(JSON.stringify(await kept()));
      press("{ENTER}");
      await app.waitFor(".now", { text: "That's the whole plan" });
      press("{ESC}");
    },
    "gives an AI the pictures with the results, and deletes one": async () => {
      const ai = await startAi(binary, notes);
      const said = await ai.use("read_results", { project: "Lantern", plan: "square" });
      const [one, two] = await kept();
      if (![one, two].every(({ file }) => said.includes(file))) throw new Error(said);
      const speed = "How fast the app ran: GPU 12 ms, longest frame of the last 10 seconds 20 ms.";
      if (!said.includes(speed) || !said.includes("GPU 9 ms") || said.split("Don't trust these numbers").length !== 2) throw new Error(said);
      live.stop();
      await ai.stop();
      await app.goTo(".notebook");
      await ask("delete_picture", { project: "Lantern", name: "square", picture: one.name });
      if (inFolder(".png").join() !== two.name || inFolder(".jpg").length !== 1) throw new Error(readdirSync(folder).join());
      rmSync(plan);
    },
  };
}
