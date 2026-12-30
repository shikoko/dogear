import { expect, type Page, test } from "@playwright/test";
import type { Plan } from "../src/planApi";
import type { Found } from "../src/runApi";
import { needs, part, run, runs } from "../src/testPlan";
import { NOTE_BOX, NOTES, OVERVIEW, PLAN, step } from "./made-up";
import { cutOff, openPage, sent } from "./stand-in";

const BUILD = "npm run build";
const build = step("Pull and build", {
  parts: [
    part("do", "Get the newest code"),
    part("run", "", ["git pull"]),
    needs("closed", "Unreal", "UnrealEditor.exe"),
    needs("branch", "feature/rainy-evenings-in-the-square-behind-the-bakery"),
    part("do", "Build the game"),
    part("run", "", [BUILD]),
    part("see", "it ends with: Lantern Town is ready"),
  ],
});
const plan: Plan = { ...PLAN, before: {}, answers: {}, on: build.key, sections: [{ name: "Build", about: "", steps: [build, step("Walk in the rain")] }] };
const state = runs({ branch: plan.branch, runs: [run(build.key, "git pull")] });
const NOT_YET: Found[] = [
  { met: false, words: "Unreal is still open. Close it first." },
  { met: false, words: "The code is on feature/a-very-long-branch-name-for-the-evening-rain, and this needs feature/rainy-evenings-in-the-square-behind-the-bakery." },
];
const SO: Found[] = [
  { met: true, words: "Unreal is closed." },
  { met: true, words: "The code is on feature/rainy-evenings-in-the-square-behind-the-bakery." },
];
const running = [{ project: plan.project, version: plan.version }];
const ran = async (page: Page) => (await sent(page)).filter(([command]) => command === "run_command").length;

for (const [name, found] of [["isn't so yet", NOT_YET], ["is so", SO]] as const) {
  test(`what a command needs fits when it ${name}`, async ({ page }) => {
    for (const [width, height] of [[760, 480], [1100, 740], [1920, 1080]] as const) {
      await page.setViewportSize({ width, height });
      await openPage(page, { label: "notebook", overview: { ...OVERVIEW, running }, notes: NOTES, plans: [plan], runs: state, others: { look_at_needs: found } });
      await page.getByRole("navigation").getByRole("button", { name: /^Rainy evenings/ }).first().click();
      await expect(page.locator(".need").first()).toHaveText(found[0]!.words);
      expect(await page.locator(".plan .open .body").evaluate((it) => it.scrollWidth - it.clientWidth)).toBe(0);
      expect(await cutOff(page)).toEqual([]);
      // It's the yellow one only if it can start.
      await expect(page.getByRole("button", { name: `Run ${BUILD}` })).toHaveClass(found === SO ? "pixel accent" : "pixel");
    }
  });

  test(`what a command needs fits in the small box when it ${name}`, async ({ page }) => {
    await page.setViewportSize({ width: 520, height: 520 });
    await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan, project: "Lantern" }, plans: [plan], runs: state, others: { look_at_needs: found } });
    await expect(page.locator(".need").first()).toHaveText(found[0]!.words);
    await page.keyboard.press("r");
    if (found === SO) await expect.poll(() => ran(page)).toBe(1);
    else await expect(page.getByRole("alert")).toContainText("It didn't start. Unreal is still open.");
    expect(await ran(page)).toBe(found === SO ? 1 : 0);
    expect(await page.locator(".what").evaluate((it) => it.scrollWidth - it.clientWidth)).toBe(0);
    expect(await cutOff(page)).toEqual([]);
    await expect(page.locator("footer")).toBeInViewport({ ratio: 1 });
  });
}

test("a key works from the moment that what it does is on the screen", async ({ page }) => {
  await page.addInitScript(() => {
    const watching = new MutationObserver(() => {
      if (!document.querySelector("[data-next-to-run]")) return;
      watching.disconnect();
      document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "r", bubbles: true }));
    });
    watching.observe(document, { subtree: true, childList: true });
  });
  await openPage(page, { label: "note", noteBox: { ...NOTE_BOX, plan, project: "Lantern" }, plans: [plan], runs: state, others: { look_at_needs: SO } });
  await expect.poll(() => ran(page)).toBe(1);
});
