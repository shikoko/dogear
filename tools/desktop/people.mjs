// Two people and a project that one of them shares, in the test of the real app: the first makes an invitation, the second
// opens it and joins, both add something, and the second is taken out again. They take turns with the same Dogear, as only
// one can be open, and each has a folder of notes and a name of their own. run.mjs runs these steps between its own.
import { execFileSync, spawn } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** A note that was made before, with a picture and a video. */
const NOTE = "It closed";
const ADDED = "It closes here too";
const PLAN = "wicks.md";

/**
 * `app` gives the Dogear that's open, `as` closes it and opens it with another folder of notes, and `ask` asks it something.
 * `mine` and `theirs` are the two folders. `server` says where the server of the cloud copy is.
 */
export function peopleSteps({ app, as, ask, until, binary, mine, theirs, server }) {
  /** What opens Dogear, as on the button of the invitation's page. */
  let opens = "";
  const plan = (home) => join(home, "Lantern", "plans", PLAN);
  /** As the PC and the cloud copy both had it last (copy/src/shared/seen.rs). */
  const both = (home, path = join("plans", PLAN)) => {
    const file = join(home, ".shared", "Lantern", "words", path);
    return existsSync(file) ? readFileSync(file, "utf8") : "";
  };
  const noteIn = (home) => {
    const project = join(home, "Lantern");
    const all = (existsSync(project) ? readdirSync(project) : []).filter((id) => existsSync(join(project, id, "note.json")));
    return all.map((id) => ({ id, folder: join(project, id), ...JSON.parse(readFileSync(join(project, id, "note.json"), "utf8")) })).find((it) => it.text === NOTE);
  };
  const isAdded = (home) => Boolean(noteIn(home)?.added?.some((it) => it.text === ADDED));
  const shared = async () => (await ask("people")).projects[0];
  const settled = async () => {
    const it = await shared();
    if (it?.problem) throw new Error(it.problem);
    return it && it.left === 0 && !it.offline;
  };
  const people = async () => {
    // It's chosen already if there's no other.
    if ((await app().execute("return document.querySelector('.project-switch b').textContent;")) !== "Lantern") {
      await app().click(".project-switch button");
      await app().click(".project-switch .menu button", "Lantern");
    }
    await app().click(".sidebar button", "People");
  };

  return {
    "shares a project, and copies an invitation": async () => {
      writeFileSync(plan(mine), "# Wicks\n\n- Look at the wick\n");
      await app().click(".sidebar button", "Back");
      await people();
      await app().type(".cloud li input", "Ana");
      await app().click(".cloud li button", "Copy the invitation");
      await app().waitFor("main", { text: "Waiting for them to open the link", timeout: 60_000 });
      const link = execFileSync("powershell", ["-NoProfile", "-Command", "Get-Clipboard -Raw"], { encoding: "utf8" }).trim();
      const page = await fetch(link).then((answer) => answer.text());
      const [, code] = /dogear:\/\/join\/[^/"]+\/([0-9a-f]{32})"/.exec(page) ?? [];
      if (!code || !page.includes("invites you to test Lantern")) throw new Error(`${link} gives\n${page.replace(/<(style|svg).*?<\/\1>/gs, "")}`);
      // The stand-in for Cloudflare can't be at the server's real address.
      opens = `dogear://join/${new URL(await server()).host}/${code}`;
      await until("Sending the project", async () => (await settled()) && both(mine), 60);
    },
    "opens the invitation on the other one's PC, and joins": async () => {
      await as(theirs);
      // As Windows does with such a link. That Dogear gives it to the one that's open.
      spawn(binary, [opens], { env: { ...process.env, DOGEAR_HOME: theirs } });
      await app().goTo(".notebook");
      await app().waitFor("h1", { text: "invites you to test Lantern" });
      await app().type("form input", "Tom");
      await app().click("form button", "Join");
      await app().waitFor("h1", { text: "You're in" });
      await until("Getting everything", async () => (await settled()) && both(theirs) && noteIn(theirs)?.clip, 60);
      const { folder, picture, clip } = noteIn(theirs);
      for (const file of [picture, clip]) {
        const [here, there] = [folder, noteIn(mine).folder].map((it) => readFileSync(join(it, file)));
        if (!here.equals(there)) throw new Error(`${file} is another one`);
      }
      const { me, people: all } = await shared();
      if (me !== 2 || all.map((it) => it.name).join() !== "Ana,Tom") throw new Error(JSON.stringify({ me, all }));
    },
    "sends what the other one adds": async () => {
      const { id } = noteIn(theirs);
      await ask("add_to_note", { project: "Lantern", id, text: ADDED });
      writeFileSync(plan(theirs), `${readFileSync(plan(theirs), "utf8")}- Light it\n`);
      await until("Sending it", async () => (await settled()) && both(theirs).includes("Light it") && both(theirs, join(id, "note.json")).includes(ADDED), 60);
    },
    "gets it on the first one's PC, and takes the other one out": async () => {
      await as(mine);
      await until("Getting it", () => isAdded(mine) && readFileSync(plan(mine), "utf8").includes("Light it"), 60);
      await people();
      await app().click(".people li button", "Remove");
      await app().click(".people .sure button", "Remove Tom");
      await until("Taking Tom out", async () => (await shared()).members.length === 1);
    },
    "takes the project off the other one's PC, and stops sharing it": async () => {
      await as(theirs);
      await app().waitFor(".problem", { text: "You aren't in Lantern any more", timeout: 60_000 });
      if (existsSync(join(theirs, "Lantern"))) throw new Error("The project is still there");
      await as(mine);
      await people();
      await app().click(".about-cloud button", "Stop sharing");
      await app().click(".about-cloud button", "Stop sharing it");
      await app().waitFor("main", { text: "Say who you are" });
      if (!isAdded(mine)) throw new Error("What the other one added is gone");
      await app().click('button[aria-label="Settings"]');
      await app().click(".sidebar button", "Cloud copy");
      await app().waitFor(".cloud .state", { text: "Copied", timeout: 60_000 });
    },
  };
}
