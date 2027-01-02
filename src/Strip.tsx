import { useEffect, useState } from "react";
import { took } from "./lib/runs";
import { onTold, type Told, toldRun } from "./runApi";
import { RunDots } from "./RunState";
import "./styles/strip.css";

/** The line over the app you're in when a command ends, for a few seconds, and as long as a test run goes on. It can't be clicked. */
export function Strip() {
  const [told, setTold] = useState<Told | null>(null);
  useEffect(() => {
    const read = () => void toldRun().then(setTold);
    read();
    const stop = onTold(read);
    return () => void stop.then((it) => it());
  }, []);
  if (!told) return null;
  if (told.step) return <InRun {...told.step} shortcut={told.shortcut} />;
  return (
    <main className={`told is-${told.state}`} role="status">
      <RunDots state={told.state} small />
      <span className="says">
        <code>{told.command}</code>
        <span>{told.state === "failed" ? `failed after ${took(told.seconds)}` : `worked, in ${took(told.seconds)}`}</span>
      </span>
      {told.shortcut && <kbd>{told.shortcut}</kbd>}
    </main>
  );
}

/** Where a test run is. */
function InRun({ at, of, title, back = false, shortcut }: NonNullable<Told["step"]> & Pick<Told, "shortcut">) {
  const isOver = at === 0 && !back;
  const state = isOver ? "worked" : "running";
  const [name, words] = back ? ["Your story is coming back", "Leave the app open"] : isOver ? ["The test run is over", "Dogear has the films"] : [`Step ${at} of ${of}`, title];
  return (
    <main className={`told is-${state}`} role="status">
      <RunDots state={state} small />
      <span className="says">
        <b>{name}</b>
        <span className="its-title">{words}</span>
      </span>
      {at > 0 && shortcut && (
        <>
          <kbd>{shortcut}</kbd>
          <small>stops it</small>
        </>
      )}
    </main>
  );
}
