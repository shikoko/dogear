// How the small box changes in the real app: at once, without going away, and what's above it is for the app behind it.
// run.mjs runs these steps between its own, with the box open at the last step of its plan.
import { rmSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { goTo, openPlan } from "./going.mjs";

const NOTE = "Dogear note";

/** `title` is the name of the app's window. */
export function boxSteps({ app, press, place, until, title }) {
  const tall = () => app.execute("return document.querySelector('.note').offsetHeight;");
  /** The title of the window that a click so far above the bottom of the box is for. */
  const under = (up) => {
    const [left, , right, bottom] = place("-Title", NOTE).split(",").map(Number);
    return place("-At", `${Math.round((left + right) / 2)},${bottom - up}`);
  };
  const ends = (what, height) =>
    until(what, async () => Math.abs((await tall()) - height) < 2 && under(height - 12) === NOTE && under(height + 12) !== NOTE);

  return {
    "keeps the small box in sight when its step changes, and when you press the shortcut again": async () => {
      await ends("The small box ending where its step does", 212);
      // As often as the screen is drawn, and the box stays the same one.
      await app.execute(`
        const box = document.querySelector('.note');
        window.gone = 0;
        const look = () => {
          const now = document.querySelector('.note');
          if (now !== box || getComputedStyle(now).opacity !== '1' || now.offsetHeight < 200) window.gone++;
          if (window.gone < 1000) requestAnimationFrame(look);
        };
        look();`);
      place("-Title", title, "-Front");
      await app.waitFor(".no-keys", { text: "Alt+A to use the keys" });
      press("%a");
      await until("The small box having the keys again", () => app.execute("return document.hasFocus() && !document.querySelector('.no-keys');"));
      press("{LEFT}");
      await app.waitFor(".now", { text: "Open the door" });
      const height = await tall();
      if (height < 252) throw new Error(`The box is ${height} tall`);
      await ends("The small box being whole when it grows", height);
      press("{RIGHT}");
      await app.waitFor(".now", { text: "Walk through it" });
      await ends("The small box ending lower again", 212);
      const gone = await app.execute("const gone = window.gone; window.gone = 1000; return gone;");
      if (gone) throw new Error(`The small box wasn't there ${gone} times`);
    },
  };
}

/** Once every step of the only plan has an answer, and the box is closed. `project` is the folder of its notes. */
export function nextPlanSteps({ app, press, until, project, title }) {
  const plans = join(project, "plans");
  /** A plan from an hour ago, or from before that. An older one doesn't come by itself. */
  const write = (name, steps, hours = 1) => {
    const file = join(plans, `${name.toLowerCase()}.md`);
    writeFileSync(file, [`# ${name}`, "", ...steps.map((step) => `- ${step}`), ""].join("\n"));
    const before = new Date(Date.now() - hours * 60 * 60 * 1000);
    utimesSync(file, before, before);
  };
  const remove = (name) => ["md", "json"].forEach((kind) => rmSync(join(plans, `${name.toLowerCase()}.${kind}`)));
  const inBox = async (words) => {
    await app.goTo(".window-note .now");
    await app.waitFor(".now", { text: words });
  };
  const inNotebook = async (words) => {
    await app.goTo(".notebook");
    await app.waitFor(".plan h1", { text: words });
  };
  const open = async (words) => {
    press("%a", title);
    await inBox(words);
    await until("The small box having the keys", () => app.execute("return document.hasFocus();"));
  };

  return {
    "goes on to the next plan in the small box, which the shortcut shows from then on": async () => {
      write("Bells", ["Ring the bell"]);
      await open("That's the whole plan");
      await app.waitFor(".now small", { text: "Next: Bells" });
      press("n");
      await app.waitFor(".now", { text: "Ring the bell" });
      press("{ESC}");
      await open("Ring the bell");
      press("{ESC}");
      remove("Bells");
    },
    "goes to the same plan and step in the notebook and in the small box, from either of them": async () => {
      write("Gongs", ["Hit the gong", "Hear the gong"]);
      write("Drums", ["Beat the drum"], 2);
      await app.goTo(".notebook");
      await openPlan(app, "Gongs");
      await app.click("button", "Start");
      await open("Hit the gong");
      press("{RIGHT}");
      await inBox("Hear the gong");
      await inNotebook("Hear the gong");
      // The box stays open from here on, and nobody presses the shortcut for it.
      await app.click("button[aria-label='Back']");
      await inBox("Hit the gong");
      await app.goTo(".notebook");
      await openPlan(app, "Drums");
      await inBox("Beat the drum");
      await open("Beat the drum");
      press("{ENTER}");
      await app.waitFor(".now small", { text: "Next: Gongs" });
      press("n");
      await inBox("Hit the gong");
      await inNotebook("Hit the gong");
      await goTo(app, "Home");
      await open("Hit the gong");
      press("{ESC}");
      remove("Gongs");
      remove("Drums");
    },
  };
}
