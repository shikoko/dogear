import { FilmDots, PlayDots, RunningDots, StopDots } from "./dots";
import { SureButtons, SureToRun } from "./SureToRun";
import { NotRun } from "./ToRunRow";
import { LiveLine } from "./LiveLine";
import type { Live } from "./testRunApi";
import type { Alone } from "./useAlone";
import { useKeys } from "./useKeys";
import "./styles/alone.css";
import "./styles/pixel-button.css";

/** Over the lines of a step that Dogear does by itself: what will happen, or what's happening. */
export function AloneHere({ alone, app, live }: { alone: Alone; app: string; live?: Live | undefined }) {
  const { isOn, isOpen, keeps, isBack, left, asking } = alone;
  return (
    <section className="alone">
      <h2>
        {isOn ? <RunningDots /> : <FilmDots />} <span className="caps">{isOn ? "Dogear is doing this step" : "Dogear does this step"}</span>
      </h2>
      {isOn && !isBack && live && <LiveLine live={live} />}
      {asking && <SureToRun asking={asking} />}
      <p role="status" hidden={!!asking}>
        {isOn
          ? isBack
            ? `The step is over. Leave ${app} open until your story is back.`
            : `Leave ${app} in front, and don't touch it.`
          : isOpen
            ? `Press Start, and it goes through these lines in ${app} and films them.`
            : `Open ${app} first. Then press Start, and Dogear goes through these lines in it and films them.`}
        {!isOn && keeps && (
          <>
            {" "}
            Your story stays as it is: Dogear gives <code>story keep</code> first, and <code>story back</code> at the end.
          </>
        )}
      </p>
      {left.length > 0 && <NotRun app={app} commands={left} />}
    </section>
  );
}

/** In the place of the answers meanwhile. */
export function AloneBar({ alone }: { alone: Alone }) {
  const { isOn, isOpen, isBack, isStarting, asking, start, stop, onNotNow } = alone;
  useKeys(isOn || asking ? null : { escape: onNotNow, ...(isOpen && { enter: start }) });
  return (
    <div className="answer">
      <div className="actions">
        {isOn ? (
          <button type="button" className="pixel" disabled={isBack} onClick={stop}>
            <StopDots /> <span className="caps">Stop it</span>
          </button>
        ) : asking ? (
          <SureButtons asking={asking} />
        ) : (
          <>
            <button type="button" className="pixel accent" aria-keyshortcuts="Enter" disabled={!isOpen || isStarting} onClick={start}>
              <PlayDots /> <span className="caps">Start</span> <kbd aria-hidden="true">Enter</kbd>
            </button>
            <button type="button" className="pixel" aria-keyshortcuts="Escape" onClick={onNotNow}>
              <span className="caps">Not now</span> <kbd aria-hidden="true">Esc</kbd>
            </button>
          </>
        )}
      </div>
    </div>
  );
}
