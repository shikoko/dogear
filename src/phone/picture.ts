/** No side of a picture is longer. An iPhone's own are four times as big, and there's only so much room in the cloud copy. */
const LONGEST = 2400;

/** A picture from the iPhone, as a JPEG of a size that can be sent. It also leaves out where it was taken. */
export async function toSend(file: Blob): Promise<Blob> {
  const unreadable = "That picture can't be read. Choose another one.";
  // Safari shows every kind of picture that an iPhone takes, and turns it the right way up.
  const picture = new Image();
  picture.src = URL.createObjectURL(file);
  try {
    await picture.decode().catch(() => {
      throw unreadable;
    });
    const smaller = Math.min(1, LONGEST / Math.max(picture.naturalWidth, picture.naturalHeight));
    const canvas = document.createElement("canvas");
    canvas.width = Math.round(picture.naturalWidth * smaller);
    canvas.height = Math.round(picture.naturalHeight * smaller);
    canvas.getContext("2d")?.drawImage(picture, 0, 0, canvas.width, canvas.height);
    const made = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/jpeg", 0.85));
    if (!made) throw unreadable;
    return made;
  } finally {
    URL.revokeObjectURL(picture.src);
  }
}
