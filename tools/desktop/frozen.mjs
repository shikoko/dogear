// Watches Dogear's pages, so that a step that fails can say which of them still answer, and what one that doesn't is busy
// with. It asks the pages themselves and not the driver, which waits for a page that doesn't answer.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** How long a page has to answer, in milliseconds. */
const ANSWERS = 5000;
const NOW = "[document.readyState, document.visibilityState, Math.round(performance.now() / 1000) + ' s', document.body.innerText.slice(0, 80)].join(', ')";
const later = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Starts watching. `processes` gives what frozen.ps1 says. What this gives back says how it all is, in lines of text. */
export async function watch(processes) {
  const pages = await openPages(JSON.parse(processes())).catch((error) => error);
  return async () => {
    const lines = JSON.parse(processes()).map(
      ({ kind, id, busy, answers }) => `${kind} ${id}: ${busy} of a processor${answers === false ? ", its window doesn't answer" : ""}`,
    );
    if (pages instanceof Error) return [...lines, `Its pages can't be asked: ${pages.message}`];
    return [...lines, ...(await Promise.all(pages.map(async ({ url, says }) => `${url}: ${await says()}`)))];
  };
}

async function openPages(processes) {
  const folders = processes.map((it) => it.folder).filter((it) => typeof it === "string");
  const file = folders.flatMap((folder) => [join(folder, "DevToolsActivePort"), join(folder, "EBWebView", "DevToolsActivePort")]).find(existsSync);
  if (!file) throw new Error(`there's no address in ${folders.join(" or ") || "any folder"}`);
  const address = `http://127.0.0.1:${readFileSync(file, "utf8").split("\n")[0].trim()}/json/list`;
  const pages = await fetch(address, { signal: AbortSignal.timeout(ANSWERS) }).then((answer) => answer.json());
  return Promise.all(pages.filter((it) => it.type === "page").map(openPage));
}

async function openPage({ url, webSocketDebuggerUrl }) {
  const socket = new WebSocket(webSocketDebuggerUrl);
  let last = 0;
  const heard = new Map();
  let paused = null;
  socket.addEventListener("message", ({ data }) => {
    const { id, method, params, result } = JSON.parse(data);
    if (id) heard.set(id, result);
    if (method === "Debugger.paused") paused = params.callFrames;
  });
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve, { once: true });
    socket.addEventListener("error", () => reject(new Error(`${url} can't be reached`)), { once: true });
  });
  const send = (method, params = {}) => {
    socket.send(JSON.stringify({ id: ++last, method, params }));
    return last;
  };
  const until = async (is) => {
    for (const end = Date.now() + ANSWERS; !is() && Date.now() < end; ) await later(50);
    return is();
  };
  // A page that's busy can only be stopped, to see where it is, if this was asked before.
  send("Debugger.enable");

  async function says() {
    const asked = send("Runtime.evaluate", { expression: NOW });
    if (await until(() => heard.has(asked))) return `it answers (${heard.get(asked)?.result?.value})`;
    send("Debugger.pause");
    if (!(await until(() => paused))) return "it doesn't answer, and isn't running its own code";
    const at = paused.slice(0, 8).map((it) => `${it.functionName || "?"} (${it.url.split("/").at(-1)}:${it.location.lineNumber + 1}:${it.location.columnNumber})`);
    return `it doesn't answer, as it's busy in ${at.join(" < ")}`;
  }
  return { url, says };
}
