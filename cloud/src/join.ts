// The page that an invitation opens in a browser. Its button opens Dogear, which has a page of its own about it. Nobody
// joins here, so that looking at the link changes nothing: chats do that too, to say what it is.
import pixelButton from "../../src/styles/pixel-button.css?inline";
import dots from "../../src/styles/dots.css?inline";
import person from "../../src/styles/person.css?inline";
import theme from "../../src/styles/theme.css?inline";
import { type Mood, MOODS } from "../../src/dogPictures";
import { NAME } from "../../src/lib/wordmark";
import { escape } from "./consent";
import type { Shared } from "./shared";
import own from "./join.css?inline";

/** Where to get Dogear. There's a page for the newest one only once there's a release that isn't a beta. */
const GET = "https://github.com/shikoko/dogear/releases";
const LIT: Record<string, string> = { "#": "lit", "+": "lit yellow", o: "lit half" };

export type About = ReturnType<Shared["about"]>;

/** The same picture made of lights as the app's (src/dots.tsx). */
function lights(rows: string[], size: number, name: string, label = ""): string {
  const width = rows[0].length;
  const all = rows.flatMap((row, y) =>
    [...row].map((light, x) =>
      LIT[light] ? `<rect class="${LIT[light]}" x="${(x * 3 + 0.3).toFixed(1)}" y="${(y * 3 + 0.3).toFixed(1)}" width="2.4" height="2.4" rx=".5"/>` : "",
    ),
  );
  const says = label ? `role="img" aria-label="${label}"` : 'aria-hidden="true"';
  return (
    `<svg class="dots ${name}" width="${width * size}" height="${rows.length * size}" ` +
    `viewBox="0 0 ${width * 3} ${rows.length * 3}" ${says}>${all.join("")}</svg>`
  );
}

function page(title: string, mood: Mood, body: string, status: number): Response {
  const html =
    `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width">` +
    `<meta name="robots" content="noindex"><title>${title}</title><meta property="og:title" content="${title}">` +
    `<style>${theme}${dots}${pixelButton}${person}${own}</style>` +
    `${lights(NAME, 2.9, "wordmark", "Dogear")}<main>${lights(MOODS[mood][0].rows, 6, "dog")}${body}</main></html>`;
  const headers = {
    "Content-Type": "text/html; charset=utf-8",
    "Cache-Control": "no-store",
    // Everything it needs is in it, and the address has the invitation, so nobody else is told that.
    "Content-Security-Policy": "default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:; frame-ancestors 'none'",
    "Referrer-Policy": "no-referrer",
    "X-Content-Type-Options": "nosniff",
  };
  return new Response(html, { status, headers });
}

/** `at` is the server's own address, and `about` nothing if the invitation doesn't work. */
export function joining(at: string, code: string, about: About | undefined): Response {
  if (!about) {
    const title = "This invitation doesn&#39;t work any more";
    const words = "Each one is for one person, and works for 7 days. Ask for a new one.";
    return page(title, "asleep", `<h1>${title}</h1><p>${words}</p>`, 404);
  }
  const [by, project] = [escape(about.by), escape(about.name)];
  const opens = `dogear://join/${new URL(at).host}/${code}`;
  return page(
    `${by} invites you to test ${project}`,
    "happy",
    `<h1><span class="person">${by}</span> invites you to test ${project}</h1>
     <p>In Dogear, you see the same test plans and notes, and nobody tests the same thing twice.</p>
     <a class="pixel accent" href="${escape(opens)}"><span class="caps">Open Dogear</span></a>
     <p class="get">No Dogear yet? <a href="${GET}">Get it for Windows</a>, then come back to this page. It&#39;s free.</p>`,
    200,
  );
}
