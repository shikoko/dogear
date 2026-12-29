import { keepFrame } from "../filmApi";

/** Gives the app the picture of the film that's showing, in its full size, for the note you're about to write. If that
 * fails, it's false: the note is saved without it and says so, as what you type matters more. */
export async function keepPicture(video: HTMLVideoElement | undefined): Promise<boolean> {
  try {
    if (!video?.videoWidth) return false;
    if (video.seeking) await new Promise((then) => video.addEventListener("seeked", then, { once: true }));
    const canvas = document.createElement("canvas");
    [canvas.width, canvas.height] = [video.videoWidth, video.videoHeight];
    canvas.getContext("2d")?.drawImage(video, 0, 0);
    const png = await new Promise<Blob | null>((then) => canvas.toBlob(then, "image/png"));
    if (!png) return false;
    await keepFrame(new Uint8Array(await png.arrayBuffer()));
    return true;
  } catch {
    return false;
  }
}
