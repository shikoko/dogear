// The wiki in the real app: an AI writes a page over MCP, and its buttons work in the notebook and over the app, which is
// made up (live.mjs). run.mjs runs these steps between its own.
import { rmSync } from "node:fs";
import { basename, join } from "node:path";
import { startAi } from "./ai.mjs";
import { goTo } from "./going.mjs";
import { liveApp } from "./live.mjs";

const page = (picture) => `# The bakery
Page: bakery
Kind: Places
Where: Old Street
Picture: ${picture}: Its door

Bread is cheaper here in the evening.

## How it goes
- Buy a loaf [id: loaf]
  There: \`go bakery\`
  See: Ana waves

## Quick actions
- Fill the shelves
  There: \`go bakery\`
  Do: \`bakery fill\`
- Start it over
  Sure: Your bread will be gone. Start over?
  Do: \`bakery reset\`
`;

/** `window` is the window that's recorded: its title, and the id of its process. `project` is the folder of its notes, and
 * `picture` any PNG. */
export function wikiSteps({ app, ask, press, until, named, binary, notes, project, picture, window }) {
  const saying = { area: "Harbour", takesYouThere: true, runsCommands: ["go", "bakery"] };
  const live = liveApp(window.pid, saying);
  const hasKeys = () => until("The small box having the keys", () => app.execute("return document.hasFocus();"));
  const wasAsked = (wanted) => {
    const asked = live.asked.splice(0);
    if (JSON.stringify(asked) !== JSON.stringify(wanted)) throw new Error(JSON.stringify({ asked, wanted }, null, 2));
  };

  return {
    "shows a page of the wiki that an AI wrote, and asks before a button that says so": async () => {
      const ai = await startAi(binary, notes);
      await ai.use("send_pages", { project: basename(project), pages: [page(picture)] });
      await ai.stop();
      live.start();
      await app.goTo(".notebook");
      await goTo(app, "Wiki");
      await app.click(".page-cards .card", "The bakery");
      await app.waitFor(".wiki-page h1", { text: "The bakery" });
      await until("Showing its picture", () => app.execute("return document.querySelector('.wiki-page img')?.naturalWidth > 0;"));
      await app.click(".quick-actions button", "Start it over");
      await app.waitFor(".quick-actions .asks", { text: "Your bread will be gone" });
      wasAsked([]);
      await app.click(".quick-actions button", "Yes");
      await until("Asking the app", () => live.asked.length > 0);
      wasAsked([{ command: "bakery reset", sure: true }]);
      live.problem = "The oven is still hot.";
      await app.click(".quick-actions button", "Fill the shelves");
      await app.waitFor(".quick-actions .why-not", { text: live.problem });
      // It stopped at the first line.
      wasAsked([{ command: "go bakery" }]);
      live.problem = "";
    },
    "finds the page over the app, and does its button there": async () => {
      saying.area = "New Bridge";
      // The app only says so in a moment, and it stands still while a key is pressed.
      await new Promise((resolve) => setTimeout(resolve, 1000));
      press("%x", window.title);
      await app.goTo(".window-note .on-wiki");
      // You've gone somewhere else since you read it, so it's the list.
      await app.waitFor(".box-pages .page-row", { text: "The bakery" });
      await hasKeys();
      press("bak{ENTER}");
      await app.waitFor(".on-wiki .its-title", { text: "The bakery" });
      press("1");
      await app.waitFor(".its-actions .is-worked", { text: "Fill the shelves" });
      wasAsked([{ command: "go bakery" }, { command: "bakery fill" }]);
      await hasKeys();
    },
    "keeps a note with the page that it was made at": async () => {
      press("w");
      await app.waitFor(".window-note textarea");
      await hasKeys();
      press("No bread left{ENTER}");
      const made = await until("Saving the note", () => named("No bread left", (note) => note.picture));
      if (made.page !== "bakery") throw new Error(JSON.stringify(made, null, 2));
      await app.goTo(".notebook");
      await app.waitFor(".page-notes", { text: "No bread left" });
    },
    "makes a test plan of how it goes": async () => {
      await app.click("button.test-this");
      await app.waitFor(".plan-end", { text: "The bakery" });
      const plan = (await ask("plans")).find((it) => it.page === "bakery");
      if (plan?.sections[0]?.steps[0]?.key !== "loaf") throw new Error(JSON.stringify(plan, null, 2));
      live.stop();
      rmSync(join(project, "plans", `${plan.name}.md`));
      rmSync(join(project, "pages"), { recursive: true, maxRetries: 10, retryDelay: 300 });
    },
  };
}
