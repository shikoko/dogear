// Test cases in the real app: an AI writes them over MCP, a page of the wiki shows them, and one is tested, with a command
// whose answer Dogear compares. The app is made up (live.mjs). run.mjs runs these steps between its own.
import { readFileSync, rmSync } from "node:fs";
import { basename, join } from "node:path";
import { startAi } from "./ai.mjs";
import { liveApp } from "./live.mjs";

const VERSION = "0.4.12";
const PAGE = "# The baker\nPage: baker\nKind: People\n\nAna sells bread until the evening.\n";
const LOAF = `# Buy a loaf
Case: loaf
Type: Quest
Part: Shops
Page: baker

- Buy one [id: buy]
  See: Ana waves
  Check: \`bag count bread\`: 1
`;
const OVEN = "# Light the oven\nCase: oven\nType: Look\nPart: Shops\nPage: baker\n\n- Light it [id: light]\n";

/** `window` is the window that's recorded: its title, and the id of its process. `project` is the folder of its notes. */
export function caseSteps({ app, until, binary, notes, project, window }) {
  const saying = { version: VERSION, runsCommands: ["bag"] };
  const live = liveApp(window.pid, saying);
  const check = ".command.runs, .command.is-worked";
  const its = { project: basename(project) };
  const kept = () => JSON.parse(readFileSync(join(project, "cases", "loaf.json"), "utf8")).results;
  const withAi = async (does) => {
    const ai = await startAi(binary, notes);
    const words = await does(ai);
    await ai.stop();
    return words;
  };

  return {
    "shows the test cases that an AI wrote on their page of the wiki, and says whether an answer is right": async () => {
      await withAi(async (ai) => {
        await ai.use("send_pages", { ...its, pages: [PAGE] });
        await ai.use("send_cases", { ...its, cases: [{ text: LOAF }, { text: OVEN }], new_types: ["Quest", "Look"], new_parts: ["Shops"] });
      });
      live.start();
      await app.goTo(".notebook");
      await app.click(".sidebar button", "Wiki");
      await app.click(".page-cards .card", "The baker");
      await app.waitFor(".page-cases .card", { text: "Light the oven" });
      await app.click(".page-cases .card", "Buy a loaf");
      await app.waitFor(".case-page .should", { text: "It should say 1" });
      // The app runs it, and says nothing.
      await app.click(check, "bag count bread");
      await app.waitFor(".case-page .why-not", { text: "didn't say what came of it" });
      live.said = "0";
      await app.click(check, "bag count bread");
      await app.waitFor(".case-page .should.is-wrong", { text: "It said 0, and should say 1" });
    },
    "tests one of them, and keeps how it went": async () => {
      await app.click(".sidebar button", "Test cases");
      await app.waitFor(".case-table .its-title", { text: "Light the oven" });
      await app.click(".case-table .its-title", "Buy a loaf");
      await app.click("button.test-this");
      await app.click("button", "Start");
      live.said = "1";
      await app.click(check, "bag count bread");
      await app.waitFor(".should.is-right", { text: "It said 1, as it should" });
      await app.click(".answer .actions button");
      const [result] = await until("Keeping how it went", kept);
      if (!result.passed || result.version !== VERSION) throw new Error(JSON.stringify(result, null, 2));
      // It goes back to the one that was open, and from there to all of them.
      await app.click(".sidebar button", "Test cases");
      await app.waitFor(".case-page .status", { text: "Passed" });
      await app.click(".sidebar button", "Test cases");
      await app.waitFor(".case-table section", { text: "Passed" });
    },
    "shows that one has to be tested again, and lets the AI read all of it": async () => {
      const { plan } = kept()[0];
      const words = await withAi(async (ai) => {
        await ai.use("test_again", { ...its, cases: ["loaf"], why: "Ana has a new oven" });
        const read = await ai.use("read_case", { ...its, case: "loaf" });
        return `${read}\n${await ai.use("read_results", { ...its, plan })}`;
      });
      for (const part of [`last worked in ${VERSION}`, "Ana has a new oven", "`bag count bread` said 1, which is right"]) {
        if (!words.includes(part)) throw new Error(`It doesn't say "${part}":\n${words}`);
      }
      await app.waitFor(".case-table section", { text: "Test again" });
      await app.click(".case-table .its-title", "Buy a loaf");
      await app.waitFor(".case-page .what-changed", { text: "Ana has a new oven" });
      live.stop();
      for (const ending of ["md", "json"]) rmSync(join(project, "plans", `${plan}.${ending}`));
      for (const folder of ["cases", "pages"]) rmSync(join(project, folder), { recursive: true, maxRetries: 10, retryDelay: 300 });
    },
  };
}
