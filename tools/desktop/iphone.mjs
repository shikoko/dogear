// An iPhone in the test of the real app: it's let in with the code that Dogear shows, makes a note that comes to the PC, and is
// taken out. This plays the iPhone. Its own page is tried in cloud/tests/iphone.e2e.ts. run.mjs runs these steps between its own.

const TEXT = "From the iPhone";

/** `app` is the Dogear that's open, `ask` asks it something, and `named` gives a note on the PC by its words. */
export function iphoneSteps({ app, ask, until, named, cloudflare }) {
  return {
    "lets an iPhone in, and takes it out": async () => {
      const { address, servers, subdomain } = await cloudflare.state();
      let cookie = "";
      const phone = async (what, body = {}) => {
        // The server is somewhere else here than it takes itself to be.
        const headers = { Origin: `https://${servers[0]}.${subdomain}.workers.dev`, Cookie: cookie };
        const answer = await fetch(`${address}/phone/${what}`, { method: "POST", headers, body: JSON.stringify(body) });
        cookie = answer.headers.getSetCookie()[0]?.split(";")[0] ?? cookie;
        return { status: answer.status, said: await answer.json() };
      };
      const page = await fetch(`${address}/phone`).then((answer) => answer.text());
      if (!page.includes('<div id="root">')) throw new Error(`The server has no page for an iPhone:\n${page}`);
      const before = await phone("look");
      if (before.status !== 401) throw new Error(`It's in without a code: ${JSON.stringify(before)}`);

      await app().click(".sidebar button", "Your iPhone");
      await app().click(".let-in button", "Show the code");
      await app().waitFor(".let-in .code", { timeout: 60_000 });
      const letters = await app().execute("return document.querySelector('.let-in p code').textContent;");
      const entered = await phone("in", { letters });
      if (entered.status !== 200) throw new Error(JSON.stringify(entered));
      // The code goes away by itself.
      await app().waitFor(".phones li", { text: "Opens without Face ID. Sees all your projects.", timeout: 60_000 });
      await app().waitFor(".let-in button", { text: "Show the code" });

      const { said } = await phone("look");
      if (said.project !== "Lantern" || !said.seen.notes.length) throw new Error(JSON.stringify(said).slice(0, 2000));
      const made = await phone("do", { project: "Lantern", what: "note", once: "1", text: TEXT, at: new Date().toISOString().replace(/\.\d+Z/, "+00:00") });
      if (made.status !== 200) throw new Error(JSON.stringify(made));
      await until("Getting the iPhone's note", () => named(TEXT, () => true), 60);
      const { project, id } = (await ask("notes")).find((it) => it.note.text === TEXT);
      await ask("delete_note", { project, id });

      await app().click(".phones li button", "Remove");
      await app().click(".phones .sure button", "Remove it");
      await until("Taking it out", async () => (await phone("look")).status === 401);
      await app().click(".sidebar button", "Cloud copy");
      await app().waitFor(".cloud .state", { text: "Copied", timeout: 60_000 });
    },
  };
}
