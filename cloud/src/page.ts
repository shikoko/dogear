// Dogear's page for an iPhone (src/phone), which the server carries. There's nothing of anyone's in it: what it shows, it asks
// for once it's let in (phone.ts).
import { files } from "virtual:page";

/** The page itself, which names the others. */
const SHELL = "index.html";
/** Its code, by the name that says which version it is. A page that's older than that gets itself the newer one. */
export const PAGE = Object.keys(files).find((name) => name.endsWith(".js"))?.split("/").at(-1) ?? "";

const SAFE = {
  // Only what's from here, and no other page can have this one in it.
  "Content-Security-Policy":
    "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; connect-src 'self'; img-src 'self' blob: data:; " +
    "media-src 'self' blob:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Resource-Policy": "same-origin",
  "Permissions-Policy": "camera=(), microphone=(), geolocation=()",
  "Referrer-Policy": "no-referrer",
  "Strict-Transport-Security": "max-age=31536000",
  "X-Content-Type-Options": "nosniff",
};

/** `name` is what comes after /phone/, and the page itself without one. */
export function page(name = SHELL): Response | undefined {
  const file = files[name];
  if (!file) return undefined;
  // The names of the others change with what's in them.
  const kept = name === SHELL ? "no-cache" : "public, max-age=31536000, immutable";
  const headers = { ...SAFE, "Content-Type": file.type, "Cache-Control": kept };
  return new Response(file.text ?? Uint8Array.from(atob(file.bytes ?? ""), (it) => it.charCodeAt(0)), { headers });
}
