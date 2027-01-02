// A test run in the real app: Dogear goes through two test cases by itself, in a window of its own that plays the app, and
// films each step. Before that, the app puts your story aside, and then it brings it back. One run starts from the small box
// over that window. In the last one the window closes, and the story is still aside when it opens again. run.mjs runs these
// steps between its own.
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

/** What Dogear asks an app by itself, the first time that it sees it. */
const IS_KEPT = "story is kept";
/** How long the made-up app takes to open everything again, in milliseconds. */
const OPENS_IN = 4000;

/** `openWindow` opens a window with this title that can be recorded, and gives its process. */
export function testRunSteps({ app, ask, press, front, until, isOpen, openWindow, binary, notes, project }) {
  const its = { project: basename(project) };
  const log = join(notes, "bell.log");
  let live, plan, shown, opened, film;
  const folder = () => join(project, "plans", `${plan}.run`);
  const run = () => JSON.parse(readFileSync(join(folder(), "run.json"), "utf8"));
  const planWithRun = async (title) => (await ask("plans")).find((it) => it.run && it.title === title)?.name;
  const isOver = () => existsSync(join(folder(), "run.json")) && run().ended && run();
  /** Without the one that Dogear asks by itself. */
  const given = () => live.asked.filter(({ command }) => command !== IS_KEPT);
  /** The app that plays your story. While everything opens again, it doesn't say which commands it runs. */
  const plays = (pid, commands, isAside, does = () => {}) => {
    const says = { version: "0.4.12", runsCommands: [...commands, "story"], log, framesPerSecond: 58, inFront: true };
    const { runsCommands } = says;
    let aside = isAside;
    const it = liveApp(pid, says, ({ command }) => {
      it.said = command === IS_KEPT ? (aside ? "yes" : "no") : "";
      if (command === "story keep") aside = true;
      if (command === "story back") {
        aside = false;
        delete says.runsCommands;
        setTimeout(() => ([says.runsCommands, opened] = [runsCommands, Date.now()]), OPENS_IN);
      }
      does(command, it);
    });
    it.start();
    return it;
  };
  /** Dogear asks once before it starts. A second click right after the first isn't an answer. */
  const saysYes = async (asked) => {
    await app.waitFor(".sure-to-run", { text: "The bell starts to count again" });
    if (given().length !== asked) throw new Error(`The app was asked already: ${JSON.stringify(live.asked)}`);
    await new Promise((resolve) => setTimeout(resolve, 700));
    await app.click("button", "Yes, start it");
  };
  /** Only you say how a step went. */
  const noAnswers = () => {
    const file = join(project, "plans", `${plan}.json`);
    const { answers } = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
    if (Object.keys(answers ?? {}).length) throw new Error(`The run answered: ${JSON.stringify(answers)}`);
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
      live = plays(shown.pid, ["bell", "gate"], false, (command, its) => {
        const answers = ANSWERS[command];
        if (answers) its.said = answers[Math.min(its.asked.filter((it) => it.command === command).length, answers.length) - 1];
        writeFileSync(log, command === "bell count" ? "Error: Bell: it's cracked\n" : `Did ${command}\n`, { flag: "a" });
        if (command === "gate shut") shown.kill();
      });
      await withAi("send_cases", { cases: [{ text: BELL }, { text: GATE }], new_types: ["Look"], new_parts: ["Tower"] });
      await goTo(app, "Test cases");
      await app.waitFor(".case-table .its-title", { text: "Ring the bell" });
      await app.click(".case-table li:has(.its-title[title='Ring the bell']) [role=checkbox]");
      await app.click("button", "Run without you");
      await app.waitFor(".to-run li", { text: "bell countshould say at least 3" });
      await app.waitFor(".to-run li", { text: "doesn't run lamp on for Dogear" });
      await app.waitFor(".to-run li.is-skipped", { text: "Ask who rang it" });
      await app.waitFor(".in-short li", { text: "Your story stays as it is." });
      await until("Asking the app whether your story is aside", () => live.asked.length > 0);
      if (given().length) throw new Error(`The app was asked already: ${JSON.stringify(live.asked)}`);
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
      const all = given().map(({ command, sure }) => `${command}${sure ? "" : ", and not sure"}`).join(" | ");
      const itsSteps = "bell ring | bell ring | bell ring | bell is quiet | bell is quiet | bell weight | bell count";
      if (all !== `story keep, and not sure | ${itsSteps} | story back, and not sure`) throw new Error(`The app was given: ${all}`);
      if (!(Date.parse(run().ended) >= opened)) throw new Error(`The run ended at ${run().ended}, and the app was open at ${new Date(opened).toISOString()}`);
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
      const asked = given().length;
      await more(app, "Run this step without you");
      await app.waitFor(".step-parts > li.is-yours", { text: "lamp on" });
      if (given().length !== asked) throw new Error(`The app was asked already: ${JSON.stringify(live.asked)}`);
      await app.click(".answer button", "Start");
      await saysYes(asked);
      const { steps, part, of } = await until("Ending the run of the step", () => existsSync(join(folder(), "run.json")) && run().part && run().ended && run(), 60);
      const isRight = part && of.length === 1 && steps.length === 1 && steps[0].film !== first.film && existsSync(join(folder(), steps[0].film));
      if (!isRight) throw new Error(JSON.stringify({ part, of, steps }, null, 2));
      film = steps[0].film;
      await app.waitFor("h1", { text: "Ring it three times" });
      await app.waitFor(".step-film .printed", { text: "it's cracked" });
      await app.waitFor(".alone.is-over", { text: "Dogear is done with this step" });
      await app.waitFor(".alone.is-over li", { text: "lamp on" });
      noAnswers();
    },
    "runs the step from the small box over the app, and says live how it goes": async () => {
      const asked = given().length;
      press("%a", TITLE);
      await app.goTo(".window-note .now");
      await app.waitFor(".now", { text: "Ring it three times" });
      await until("The small box having the keys", () => app.execute("return document.hasFocus();"));
      // Each thing that it says it's at, as most of them are over soon.
      await app.execute(`
        window.saw = [];
        const look = () => {
          if (!window.saw) return;
          const words = document.querySelector('.alone .live-line')?.textContent;
          if (words && words !== window.saw.at(-1)) window.saw.push(words);
          setTimeout(look, 20);
        };
        look();`);
      press("a");
      await app.waitFor(".alone", { text: "Dogear does this step" });
      press("{ENTER}");
      await app.waitFor(".alone .asks", { text: "The bell starts to count again" });
      if (given().length !== asked) throw new Error(`The app was asked already: ${JSON.stringify(live.asked)}`);
      press("y");
      await until("The app having the keys during the run", () => front() === TITLE);
      await app.waitFor(".alone", { text: "Dogear is doing this step" });
      await app.waitFor(".alone.is-over", { text: "Dogear is done with this step", timeout: 60_000 });
      await app.waitFor(".alone.is-over li", { text: "lamp on" });
      await until("The small box having the keys again", () => app.execute("return document.hasFocus();"));
      const saw = await app.execute("const saw = window.saw; window.saw = undefined; return saw;");
      for (const part of ["bell ring", "bell is quiet", "bell weight", "bell count"]) {
        if (!saw.some((words) => words.includes(part))) throw new Error(`It didn't say that it was at "${part}": ${saw.join(" | ")}`);
      }
      const { steps, ended } = run();
      if (!ended || steps.length !== 1 || steps[0].film === film) throw new Error(JSON.stringify({ steps, ended }, null, 2));
      noAnswers();
      press("{ESC}");
      await app.goTo(".notebook");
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
      if (given().at(-1).command === "story back") throw new Error("The app was asked after it closed.");
      live.stop();
      rmSync(join(project, "plans", `${plan}.md`));
      rmSync(join(project, "cases"), { recursive: true, maxRetries: 10, retryDelay: 300 });
    },
    "offers your story back once the app is open again": async () => {
      shown = openWindow(TITLE);
      await until("Opening the window again", () => isOpen(TITLE));
      live = plays(shown.pid, ["gate"], true);
      await app.waitFor(".problem.is-news", { text: "was cut off, so your story is still put aside" });
      if (given().length) throw new Error(`The app was asked already: ${JSON.stringify(live.asked)}`);
      await app.click(".problem.is-news button", "Bring it back");
      await app.waitFor(".problem.is-news", { text: "Your story is coming back" });
      await until("Bringing the story back", async () => !(await app.execute("return !!document.querySelector('.problem.is-news');")), 30);
      const all = given().map(({ command }) => command).join(" | ");
      if (all !== "story back") throw new Error(`The app was given: ${all}`);
      live.stop();
      shown.kill();
    },
  };
}
