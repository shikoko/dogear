import type { Listed } from "./api";
import { FirstThere } from "./FirstThere";
import { addresses } from "./lib/address";

/** The full-size picture comes last: it can be very big. */
export function Thumbnail({ listed }: { listed: Listed }) {
  const { thumbnail, frames, picture } = listed.note;
  return (
    <span className="thumbnail">
      <FirstThere from={addresses(listed, [thumbnail, frames.at(-1), picture])} alt="" loading="lazy" decoding="async" />
    </span>
  );
}
