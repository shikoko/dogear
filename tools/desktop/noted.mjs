// Notes made while testing, about the step and about something else. run.mjs runs these steps between its own, with the small
// box open at the last step of its plan.
export function notedSteps({ app, press, ask, until, named, title }) {
  /** From the step in the small box to a note, and back to the step over the app. */
  const note = async (text, about, then) => {
    press("%q");
    await app.waitFor(".window-note textarea");
    await app.waitFor(".about strong", { text: "Step 2 of 2" });
    await until("The note box having the keys", () => app.execute("return document.hasFocus();"));
    await then?.();
    press(`${text}{ENTER}`);
    const made = await until(`Saving "${text}"`, () => named(text, (it) => it.picture));
    press("%a", title);
    await app.goTo(".window-note .now");
    await app.waitFor(".now", { text: "Walk through it" });
    await until("The small box having the keys", () => app.execute("return document.hasFocus();"));
    const [plan] = await ask("plans");
    const key = plan.sections[0].steps[1].key;
    if (made.plan !== plan.name || (made.step ?? "") !== (about ? key : "") || plan.answers[key]) throw new Error(JSON.stringify({ made, plan }, null, 2));
  };

  return {
    "ties a note to the step you're testing, unless you say that it's about something else": async () => {
      await note("It squeaks", true);
      await app.waitFor(".now .noted", { text: "It squeaks" });
      await note("The cat is gone", false, async () => {
        press("%a");
        await app.waitFor(".about .switch", { text: "It's about step 2" });
      });
      if (await app.execute("return document.querySelectorAll('.now .noted').length;") !== 1) throw new Error("Both notes are at the step");
    },
    "marks the step wrong without asking why": async () => {
      press("w");
      await app.waitFor(".now", { text: "That's the whole plan" });
      const [plan] = await ask("plans");
      const said = plan.answers[plan.sections[0].steps[1].key];
      if (said?.verdict !== "wrong" || said.text !== "It squeaks") throw new Error(JSON.stringify(plan, null, 2));
      const { text } = await ask("plan_results", { project: plan.project, name: plan.name });
      if (!/separate from the steps:\n- "The cat is gone", not about a step/.test(text)) throw new Error(text);
      press("{LEFT}");
      await app.waitFor(".now", { text: "Walk through it" });
    },
  };
}
