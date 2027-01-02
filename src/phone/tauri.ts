// The notebook's parts ask the app on the PC for things. On an iPhone this is there instead: the pictures and videos come
// from the cloud copy, and there's nobody to ask for anything else.

/** Where the cloud copy's server has the notes, as Dogear's own code there says it. */
const NOTES = "/notes/";

/** Every picture comes in the size that an AI gets, as a whole window of a 4K screen is far too big for a phone. What's put
 *  behind it is its version. Videos only have one size. */
export const convertFileSrc = (path: string) =>
  `/phone/file/${path.replaceAll("\\", "/").replace(NOTES, "").split("/").map(encodeURIComponent).join("/")}?small=`;

export const invoke = <T,>(command: string) => Promise.reject<T>(new Error(`An iPhone can't do ${command}.`));
