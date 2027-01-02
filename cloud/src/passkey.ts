// Face ID on the iPhone. The phone makes a pair of keys that never leaves it, and signs with the secret half after Face ID has
// seen you, or after you typed the phone's own code. What's here only checks that (Web Authentication, level 2).
import { Refused } from "./env";

/** What the phone answers, in base64url. */
export interface Signed {
  /** What it was asked, and by which page. */
  client: string;
  /** What the phone says about itself. */
  about: string;
  signature: string;
}

const NO = "Your iPhone didn't unlock it. Try again.";
/** Someone is there, and it's the right one. */
const SEEN = 0b101;
/** Half of a signature. */
const HALF = 32;
/** The only kind of key that's asked for, and every iPhone has it: ES256. */
const KIND = { name: "ECDSA", namedCurve: "P-256" };

function bytes(text: string): Uint8Array<ArrayBuffer> {
  try {
    return Uint8Array.fromBase64(text, { alphabet: "base64url" }) as Uint8Array<ArrayBuffer>;
  } catch {
    throw new Refused(NO);
  }
}

const digest = async (data: Uint8Array<ArrayBuffer>) => new Uint8Array(await crypto.subtle.digest("SHA-256", data));
const isSame = (one: Uint8Array, other: Uint8Array) => one.length === other.length && one.every((byte, at) => byte === other[at]);

/** It's the answer to what was asked just now, on this server's own page, and the phone has seen who it is. */
async function check({ client, about }: Omit<Signed, "signature">, type: string, challenge: string, address: string) {
  let said: { type?: unknown; challenge?: unknown; origin?: unknown };
  try {
    said = JSON.parse(new TextDecoder().decode(bytes(client))) as typeof said;
  } catch {
    throw new Refused(NO);
  }
  const asked = new TextEncoder().encode(challenge).toBase64({ alphabet: "base64url", omitPadding: true });
  const data = bytes(about);
  const host = await digest(new TextEncoder().encode(new URL(address).hostname));
  const isRight = said.type === type && said.challenge === asked && said.origin === address;
  if (!isRight || !isSame(data.subarray(0, HALF), host) || (data[HALF] & SEEN) !== SEEN) throw new Refused(NO);
}

const read = (its: string) => crypto.subtle.importKey("spki", bytes(its), KIND, false, ["verify"]);

/** The phone has made a passkey. `its` is the half of it that anyone may know. */
export async function made(answer: Omit<Signed, "signature">, its: string, challenge: string, address: string) {
  await check(answer, "webauthn.create", challenge, address);
  await read(its).catch(() => {
    throw new Refused("Your iPhone made a key that Dogear doesn't know. Go on without Face ID.");
  });
}

/** The signature comes as two numbers with their lengths (DER), and they're wanted side by side. */
function sideBySide(signature: Uint8Array): Uint8Array<ArrayBuffer> {
  const both = new Uint8Array(HALF * 2);
  let at = 2;
  for (const end of [HALF, HALF * 2]) {
    const next = at + 2 + signature[at + 1];
    let number = signature.subarray(at + 2, next);
    while (number.length > HALF && number[0] === 0) number = number.subarray(1);
    if (signature[at] !== 2 || next > signature.length || number.length > HALF) throw new Refused(NO);
    both.set(number, end - number.length);
    at = next;
  }
  return both;
}

/** The phone has signed with it. */
export async function signed(answer: Signed, its: string, challenge: string, address: string) {
  await check(answer, "webauthn.get", challenge, address);
  const [about, client] = [bytes(answer.about), await digest(bytes(answer.client))];
  const data = new Uint8Array(about.length + client.length);
  data.set(about);
  data.set(client, about.length);
  const how = { name: "ECDSA", hash: "SHA-256" };
  if (!(await crypto.subtle.verify(how, await read(its), sideBySide(bytes(answer.signature)), data))) throw new Refused(NO);
}
