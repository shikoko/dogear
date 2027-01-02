// A test run in the real app: Dogear goes through two test cases by itself, in a window of its own that plays the app, and
// films each step. In the second run that window closes. run.mjs runs these steps between its own.
import { existsSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { startAi } from "./ai.mjs";
import { goTo, more } from "./going.mjs";
import { liveApp } from "./live.mjs";

const TITLE = "Dogear bell window";
const BELL = `# Ring the bell
Case: bell
Type: Look
Part: Tower

- Ring it three times [id: ring]
  Sure: The bell starts to count again. Is that fine?
  Do: \`lamp on\`
  Repeat: \`bell ring\`, 3 times
  Wait until: \`bell is quiet\`, 20 s
  Write down: \`bell weight\`
  See: It shines
  Check: \`bell count\`: at least 3
- Ask who rang it [id: ask]
`;
/** What the made-up app answers. The bell is only quiet at the second time it's asked. */
const ANSWERS = { "bell is quiet": ["no", "yes"], "bell weight": ["40 kg"], "bell count": ["2"] };
const GATE = "# Open the gate\nCase: gate\nType: Look\nPart: Tower\n\n- Open it [id: open]\n  Do: `gate open`\n- Shut it [id: shut]\n  Do: `gate shut`\n";

/** `openWindow` opens a window with this title that can be recorded, and gives its process. */
export function testRunSteps({ app, ask, until, isOpen, openWindow, binary, notes, project }) {
  const its = { project: basename(project) };
  const log = join(notes, "bell.log");
  let live, plan, shown;
  const folder = () => join(project, "plans", `${plan}.run`);
  const run = () => JSON.parse(readFileSync(join(folder(), "run.json"), "utf8"));
  const planWithRun = async (title) => (await ask("plans")).find((it) => it.run && it.title === title)?.name;
  const isOver = () => existsSync(join(folder(), "run.json")) && run().ended && run();
  /** Dogear asks once before it starts. A second click right after the first isn't an answer. */
  const saysYes = async (asked) => {
    await app.waitFor(".sure-to-run", { text: "The bell starts to count again" });
    if (live.asked.length !== asked) throw new Error(`The app was asked already: ${JSON.stringify(live.asked)}`);
    await new Promise((resolve) => setTimeout(resolve, 700));
    await app.click("button", "Yes, start it");
  };
  const withAi = async (tool, args) => {
    const ai = await startAi(binary, notes);
    const words = await ai.use(tool, { ...its, ...args });
    await ai.stop();
    return words;
  };

  return {
    "goes through test cases without you, and films each step": async () => {
      shown = openWindow(TITLE);
      await until("Opening the window", () => isOpen(TITLE));
      writeFileSync(log, "Bell: ready\n");
      const says = { version: "0.4.12", runsCommands: ["bell", "gate"], log, framesPerSecond: 58, inFront: true };
      live = liveApp(shown.pid, says, ({ command }) => {
        const answers = ANSWERS[command] ?? [""];
        live.said = answers[Math.min(live.asked.filter((it) => it.command === command).length, answers.length) - 1];
        writeFileSync(log, command === "bell count" ? "Error: Bell: it's cracked\n" : `Did ${command}\n`, { flag: "a" });
        if (command === "gate shut") shown.kill();
      });
      live.start();
      await withAi("send_cases", { cases: [{ text: BELL }, { text: GATE }], new_types: ["Look"], new_parts: ["Tower"] });
      await goTo(app, "Test cases");
      await app.waitFor(".case-table .its-title", { text: "Ring the bell" });
      await app.click(".case-table li:has(.its-title[title='Ring the bell']) [role=checkbox]");
      await app.click("button", "Run without you");
      await app.waitFor(".to-run li", { text: "bell countshould say at least 3" });
      await app.waitFor(".to-run li", { text: "doesn't run lamp on for Dogear" });
      await app.waitFor(".to-run li.is-skipped", { text: "Ask who rang it" });
      if (live.asked.length) throw new Error(`The app was asked already: ${JSON.stringify(live.asked)}`);
      await app.click("button", "Start the run");
      await saysYes(0);
      plan = await until("Starting the run", () => planWithRun("Ring the bell"));
      const { steps, cut } = await until("Ending the run", isOver, 60);
      const [ring] = steps;
      const [rang, quiet, weight, counted] = ring?.commands ?? [];
      const isRight = steps.length === 1 && !cut && ring.left?.join() === "lamp on" && counted?.said === "2" && counted.right === false;
      const didLines = rang?.times === 3 && !rang.refused && quiet?.waited >= 0 && !quiet.refused && weight?.written && weight.said === "40 kg";
      if (!isRight || !didLines || ring.wrong !== 1 || ring.seconds < 5) throw new Error(JSON.stringify(steps, null, 2));
      if (ring.speed?.usual !== 58 || ring.speed.lowest !== 58) throw new Error(`The frame rate isn't there: ${JSON.stringify(ring.speed)}`);
      const given = live.asked.map(({ command, sure }) => `${command}${sure ? "" : ", and not sure"}`).join(" | ");
      if (given !== "bell ring | bell ring | bell ring | bell is quiet | bell is quiet | bell weight | bell count") throw new Error(`The app was given: ${given}`);
      if (statSync(join(folder(), ring.film)).size < 20_000) throw new Error(`The film is small: ${ring.film}`);
    },
    "shows the film, and lets the AI read all of it": async () => {
      // The run left Dogear in front.
      await app.waitFor(".how-it-went", { text: "Something went wrong in 1 step" });
      await app.waitFor(".ran-step", { text: "58 fps" });
      await app.click(".ran-step", "Ring it three times");
      await app.waitFor(".step-film .printed", { text: "it's cracked" });
      await app.click(".step-film .play-sign");
      await until("Playing the film", () => app.execute("const it = document.querySelector('.step-film video'); return it?.readyState >= 2 && it.videoWidth > 300 && it.duration > 4;"));
      const words = await withAi("read_run", { step: 1 });
      for (const part of ["Gave it `bell ring` 3 times", "Wrote down `bell weight`: it said 40 kg", "it said 2, and it should say at least 3", "58 frames a second", "it's cracked"]) {
        if (!words.includes(part)) throw new Error(`It doesn't say "${part}":\n${words}`);
      }
    },
    "runs only the step you're on again, and stays there": async () => {
      const [first] = run().steps;
      const asked = live.asked.length;
      await more(app, "Run this step without you");
      await app.waitFor(".step-parts > li.is-yours", { text: "lamp on" });
      if (live.asked.length !== asked) throw new Error(`The app was asked already: ${JSON.stringify(live.asked)}`);
      await app.click(".answer button", "Start");
      await saysYes(asked);
      const { steps, part, of } = await until("Ending the run of the step", () => existsSync(join(folder(), "run.json")) && run().part && run().ended && run(), 60);
      const isRight = part && of.length === 1 && steps.length === 1 && steps[0].film !== first.film && existsSync(join(folder(), steps[0].film));
      if (!isRight) throw new Error(JSON.stringify({ part, of, steps }, null, 2));
      await app.waitFor("h1", { text: "Ring it three times" });
      await app.waitFor(".step-film .printed", { text: "it's cracked" });
      const { answers } = JSON.parse(existsSync(join(project, "plans", `${plan}.json`)) ? readFileSync(join(project, "plans", `${plan}.json`), "utf8") : "{}");
      if (Object.keys(answers ?? {}).length) throw new Error(`The run answered: ${JSON.stringify(answers)}`);
      rmSync(join(project, "plans", `${plan}.md`));
    },
    "says at which step the app closed": async () => {
      await goTo(app, "Test cases");
      await app.waitFor(".case-table .its-title", { text: "Open the gate" });
      await app.click(".case-table li:has(.its-title[title='Open the gate']) [role=checkbox]");
      await app.click("button", "Run without you");
      await app.click("button", "Start the run");
      plan = await until("Starting the run", () => planWithRun("Open the gate"));
      const { on, cut, steps } = await until("Ending the run", isOver, 60);
      if (!on.endsWith("shut") || cut !== "closed" || steps.length !== 2) throw new Error(JSON.stringify({ on, cut, steps }, null, 2));
      await app.waitFor(".how-it-went", { text: "closed at step 2" });
      live.stop();
      rmSync(join(project, "plans", `${plan}.md`));
      rmSync(join(project, "cases"), { recursive: true, maxRetries: 10, retryDelay: 300 });
    },
  };
}
