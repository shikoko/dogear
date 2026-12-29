// Two people and a project that one of them shares, in the test of the real app: the first makes an invitation, the second
// opens it and joins, both add something and saw the same, the first takes over the plan that the second started, they don't
// agree in a plan that both test, and the second is taken out again. They take turns with the same Dogear, as only one can be
// open, and each has a folder of notes and a name of their own. run.mjs runs these steps between its own.
import { execFileSync, spawn } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** A note that was made before, with a picture and a video. */
const NOTE = "It closed";
const ADDED = "It closes here too";
const PLAN = "wicks.md";
/** Both test this one. */
const EACH = "glow.md";

/**
 * `app` gives the Dogear that's open, `as` closes it and opens it with another folder of notes, and `ask` asks it something.
 * `mine` and `theirs` are the two folders. `server` says where the server of the cloud copy is.
 */
export function peopleSteps({ app, as, ask, until, binary, mine, theirs, server }) {
  /** What opens Dogear, as on the button of the invitation's page. */
  let opens = "";
  const plan = (home, name = PLAN) => join(home, "Lantern", "plans", name);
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
  const titled = async (title) => (await ask("plans")).find((it) => it.title === title);
  const wicks = () => titled("Wicks");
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
      writeFileSync(plan(mine, EACH), "# The glow\nFor: everyone\n\n- The glow looks warm\n");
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
      await app().click(".sidebar button", "All");
      await app().click(".list .card", NOTE);
      await app().waitFor(".where .person", { text: "Ana" });
      await app().click("main button", "Same here");
      await app().waitFor(".where .person", { text: "You" });
      await ask("add_to_note", { project: "Lantern", id, text: ADDED });
      writeFileSync(plan(theirs), `${readFileSync(plan(theirs), "utf8")}- Light it\n`);
      await until("Sending it", async () => (await settled()) && both(theirs).includes("Light it") && both(theirs, join(id, "note.json")).includes(ADDED), 60);
    },
    "starts a plan, and answers a step": async () => {
      await app().click(".sidebar button", "Wicks");
      await app().waitFor("main", { text: "Starting it locks it for the others." });
      await app().click(".plan-end .actions button", "Start");
      await app().waitFor(".plan-bar button", { text: "Hand it back" });
      await app().click(".answer button", "Done");
      await until("Sending the answer", async () => (await settled()) && both(theirs, join("plans", "wicks.json")).includes("done"), 60);
    },
    "answers a plan that both test": async () => {
      await app().click(".sidebar button", "The glow");
      await app().waitFor("main", { text: "It doesn't lock." });
      await app().click(".plan-end .actions button", "Start");
      await app().click(".answer button", "Done");
      await app().waitFor("main", { text: "You're done with this one" });
      await until("Sending the answer", async () => (await settled()) && both(theirs, join("plans", "glow.json")).includes("done"), 60);
    },
    "gets it on the first one's PC, where that plan is taken": async () => {
      await as(mine);
      await until("Getting it", () => isAdded(mine) && readFileSync(plan(mine), "utf8").includes("Light it"), 60);
      await until("Hearing who is on the plan", async () => (await wicks()).held?.name === "Tom", 60);
      await app().click(".sidebar button", "Wicks");
      await app().waitFor("h1", { text: "Tom is on this one" });
      const { name, sections } = await wicks();
      const [first, second] = sections[0].steps.map((it) => it.key);
      const answered = ask("answer_step", { project: "Lantern", name, keys: [second], answer: { verdict: "done" }, goOn: false });
      const refused = await answered.then(() => "It wasn't refused", (error) => error.message);
      if (!refused.includes("Tom is on this plan")) throw new Error(refused);
      await app().click(".plan-end .actions button", "Take over");
      await app().waitFor("h1", { text: "Take over from Tom?" });
      await app().click(".plan-end .actions button", "Take over");
      await app().waitFor(".plan-bar button", { text: "Hand it back" });
      const { held, answers } = await wicks();
      if (!held.mine || answers[first]?.verdict !== "done" || answers[first].by !== 2) throw new Error(JSON.stringify({ held, answers }));
      const { also, added } = noteIn(mine);
      if (also?.[0]?.by !== 2 || added.at(-1).by !== 2) throw new Error(JSON.stringify({ also, added }));
      await app().click(".plan-bar button", "Hand it back");
      await until("Handing it back", async () => !(await wicks()).held && (await settled()));
    },
    "chooses whose answer counts where they don't agree": async () => {
      const { name, sections } = await titled("The glow");
      const [{ key }] = sections[0].steps;
      await ask("answer_step", { project: "Lantern", name, keys: [key], answer: { verdict: "wrong", text: "It looks cold" }, goOn: true });
      await app().click(".sidebar button", "The glow");
      await app().waitFor("h1", { text: "You don't all agree on 1 step" });
      await app().click(".sides div:nth-child(2) button", "Choose this one");
      await app().waitFor(".sides .counts .person", { text: "Tom" });
      const { answers, each } = await titled("The glow");
      if (answers[key].verdict !== "wrong" || each.others[0].answers[key].verdict !== "done" || each.chosen[key].person !== 2) {
        throw new Error(JSON.stringify({ answers, each }));
      }
    },
    "takes the other one out": async () => {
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
