import { type ImgHTMLAttributes, useState } from "react";

/** The first of these pictures that can be read, or nothing. One can be on its way still in a shared project, or only on the
 *  PC and not in the cloud copy. */
export function FirstThere({ from, ...rest }: { from: string[] } & Omit<ImgHTMLAttributes<HTMLImageElement>, "src" | "onError">) {
  const [failed, setFailed] = useState<string[]>([]);
  const src = from.find((it) => !failed.includes(it));
  return src ? <img {...rest} src={src} onError={() => setFailed([...failed, src])} /> : null;
}
