// Face ID, as browsers have it: a passkey that only this iPhone has, for this address alone. The server keeps the half that
// can be known, and asks for a new signature each time (cloud/src/passkey.ts).
import { type Answer, ask } from "./server";

const FAILED = { is: "no", why: "Face ID didn't work. Try again." } as const;

const bytes = (text: string) => new TextEncoder().encode(text);
/** As passkeys have their bytes in an address: without the signs that mean something there. */
const inWords = (them: ArrayBuffer) => btoa(String.fromCharCode(...new Uint8Array(them))).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
const fromWords = (words: string) => Uint8Array.from(atob(words.replaceAll("-", "+").replaceAll("_", "/")), (it) => it.charCodeAt(0));

/** This browser can ask for it. */
export async function hasFaceId(): Promise<boolean> {
  if (!("PublicKeyCredential" in window)) return false;
  return PublicKeyCredential.isUserVerifyingPlatformAuthenticatorAvailable().catch(() => false);
}

/** Only from a tap, or the iPhone refuses. */
export async function turnOn(): Promise<Answer<object>> {
  const asked = await ask<{ challenge: string; user: string; name: string }>("lock-on");
  if (asked.is !== "said") return asked;
  const { challenge, user, name } = asked.said;
  const called = name || "Dogear";
  let made: PublicKeyCredential;
  try {
    made = (await navigator.credentials.create({
      publicKey: {
        challenge: bytes(challenge),
        rp: { name: "Dogear" },
        user: { id: bytes(user), name: called, displayName: called },
        pubKeyCredParams: [{ type: "public-key", alg: -7 }],
        authenticatorSelection: { authenticatorAttachment: "platform", userVerification: "required", residentKey: "preferred" },
      },
    })) as PublicKeyCredential;
  } catch {
    return FAILED;
  }
  const its = made.response as AuthenticatorAttestationResponse;
  const key = its.getPublicKey();
  if (!key) return FAILED;
  return ask("lock-with", {
    passkey: made.id,
    client: inWords(its.clientDataJSON),
    about: inWords(its.getAuthenticatorData()),
    public: inWords(key),
  });
}

export async function unlock(): Promise<Answer<object>> {
  const asked = await ask<{ challenge: string; passkey: string | null }>("unlock");
  if (asked.is !== "said" || asked.said.passkey === null) return asked;
  const { challenge, passkey } = asked.said;
  let signed: PublicKeyCredential;
  try {
    signed = (await navigator.credentials.get({
      publicKey: { challenge: bytes(challenge), allowCredentials: [{ type: "public-key", id: fromWords(passkey) }], userVerification: "required" },
    })) as PublicKeyCredential;
  } catch {
    return FAILED;
  }
  const its = signed.response as AuthenticatorAssertionResponse;
  return ask("unlocked", { client: inWords(its.clientDataJSON), about: inWords(its.authenticatorData), signature: inWords(its.signature) });
}
