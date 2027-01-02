import type { Live } from "./testRunApi";
import { TimeLeft } from "./TimeLeft";
import "./styles/live-line.css";

/** What a test run is at, in a few words, with the seconds that a wait still takes. */
export function LiveLine({ live: { at, of, now } }: { live: Live }) {
  const words = now ? null : at === 0 ? "It starts to film" : at === of ? "It finishes the film" : "Done";
  return (
    <span className="live-line">
      <b>
        {Math.max(at, 1)} of {of}
      </b>{" "}
      {now?.command && !now.place ? <code>{now.command}</code> : <span>{words ?? (now?.place ? "Going there" : "Waiting")}</span>}
      <TimeLeft until={now?.until} />
    </span>
  );
}
