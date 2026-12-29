// How the small box changes in the real app: at once, without going away, and what's above it is for the app behind it.
// run.mjs runs these steps between its own, with the box open at the last step of its plan.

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
