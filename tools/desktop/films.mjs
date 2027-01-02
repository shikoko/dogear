// A preview film in the real app: an AI sends one, you make a note on one of its frames, and say that it needs changes.
// run.mjs runs these steps between its own. The film is the one of e2e/films.e2e.ts: in picture n of 24, a white bar is
// 6 n of its 160 dots wide.
import { join } from "node:path";
import { startAi } from "./ai.mjs";
import { goTo } from "./going.mjs";

const TITLE = "The door swings open";
const WORDS = "The hinges bend here";

export function filmSteps({ app, ask, until, named, binary, notes, project, root }) {
  const keys = (key, times = 1) =>
    app.execute(
      `for (let count = 0; count < arguments[1]; count++) window.dispatchEvent(new KeyboardEvent("keydown", { key: arguments[0] }));`,
      [key, times],
    );
  const bar = (path) =>
    app.executeAsync(
      `const [path, done] = arguments;
       const image = new Image();
       image.crossOrigin = "anonymous";
       image.onerror = () => done("It can't be shown");
       image.onload = () => {
         const paper = Object.assign(document.createElement("canvas"), { width: image.width, height: image.height }).getContext("2d");
         paper.drawImage(image, 0, 0);
         const row = paper.getImageData(0, 45, image.width, 1).data.filter((_, at) => at % 4 === 0);
         done([image.width, image.height, Math.round(row.filter((it) => it > 128).length / 6)].join());
       };
       image.src = window.__TAURI_INTERNALS__.convertFileSrc(path, "asset");`,
      [path],
    );

  return {
    "shows a film that an AI sends, and keeps the frame a note is about": async () => {
      const ai = await startAi(binary, notes);
      const film = { title: TITLE, look: "Do the hinges stay in the wall?", video: join(root, "e2e", "film-1.webm") };
      const said = await ai.use("send_films", { project: "Lantern", films: [film] });
      if (!said.includes("`the-door-swings-open`")) throw new Error(said);
      await goTo(app, "Films");
      await app.click(".page-cards .card", TITLE);
      await until("Loading the film", () => app.execute("return document.querySelector('.film-page video')?.readyState >= 2;"));
      await keys("ArrowRight", 9);
      await app.waitFor(".film-controls output", { text: "frame 10 of 24" });
      await app.click(".film-under button", "Add a note");
      await app.type(".film-note textarea", WORDS);
      await app.click(".film-note button", "Save");
      const made = await until("Saving the note", () => named(WORDS, (note) => note.film && !note.saving));
      if (made.problem || made.film.frame !== 10 || made.film.version !== 1) throw new Error(JSON.stringify(made, null, 2));
      const { id } = (await ask("notes")).find((it) => it.note.text === WORDS);
      const shows = await bar(join(project, id, made.picture));
      if (shows !== "160,90,10") throw new Error(`Its picture isn't the tenth one: ${shows}`);
      const read = await ai.use("read_note", { note: id });
      // The file says a frame in whole billionths of a second, so the tenth one starts just before 0.375 s.
      if (!read.includes("version 1, at 0.37 s, frame 10")) throw new Error(read);
      await ai.stop();
    },
    "tells an AI that a film needs changes": async () => {
      await app.click(".film-under button", "Needs changes");
      await until("Saying it", async () => (await ask("films"))[0].versions[0].wrongAt);
      const ai = await startAi(binary, notes);
      const read = await ai.use("read_films", { project: "Lantern" });
      if (!read.includes("needs changes**") || !read.includes(WORDS)) throw new Error(read);
      await ai.stop();
    },
  };
}
