// How the tests of the real app go around in the notebook.

export const goTo = (app, place) => app.click(".sidebar button", place);

/** A note on one of the pages of the notes: "New", or "Fixed". */
export async function openNote(app, page, says) {
  await goTo(app, "Notes");
  await app.click(".tabs button", page);
  await app.click(".note-row", says);
}

export async function openPlan(app, name) {
  await goTo(app, "Test plans");
  await app.click(".plans-page li > button", name);
}

/** A step of the plan that's open, from the page with all of them. */
export async function openStep(app, words) {
  await app.click("button", "All steps");
  await app.click(".steps-page .step", words);
}

/** Something behind the button with the three dots. */
export async function more(app, what) {
  await app.click("button[aria-label='More']");
  await app.click(".more .menu button", what);
}
