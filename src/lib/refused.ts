/** You asked the app to do something, and it said no. As words, it's only why. */
export class Refused {
  constructor(private readonly why: string) {}

  toString() {
    return this.why;
  }
}

/** Dogear gives the app's reason, or nothing if the app did it. */
export async function unlessRefused(asked: Promise<string | null>): Promise<void> {
  const why = await asked;
  if (why) throw new Refused(why);
}
