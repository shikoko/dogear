import type { ReactNode } from "react";
import { AloneHere } from "./AloneHere";
import { BoxKey } from "./BoxKey";
import { PartDots } from "./dots";
import { NoKeys } from "./NoKeys";
import type { Live } from "./testRunApi";
import type { Alone } from "./useAlone";
import { useKeys } from "./useKeys";
import { Words } from "./Words";
import "./styles/alone.css";
import "./styles/box-alone.css";

interface Props {
  alone: Alone;
  app: string;
  live: Live | undefined;
}

/** Over the lines of a step in the small box, before Dogear does them and while it does: what will happen, what it asks first, and what
 *  it's at. */
export const BoxAlone = ({ alone, app, live }: Props) =>
  alone.asking ? (
    <div className="alone" role="alert">
      {alone.asking.questions.map(({ words }) => (
        <div className="part asks" key={words}>
          <PartDots kind="asks" small />
          <p>
            <Words text={words} />
          </p>
        </div>
      ))}
    </div>
  ) : (
    <AloneHere alone={alone} app={app} live={live} />
  );

/** The keys for it, in the place of the step's own. */
export function BoxAloneKeys({ alone, shortcut, children }: { alone: Alone; shortcut: string; children: ReactNode }) {
  const { isOn, isOpen, isBack, isStarting, asking, start, stop, onNotNow } = alone;
  const no = () => asking?.answer(false);
  useKeys(isOn || isStarting ? null : asking ? { escape: no } : { escape: onNotNow, ...(isOpen && { enter: start }) });
  return (
    <footer>
      {children}
      {!isOn && <NoKeys shortcut={shortcut} />}
      {isOn ? (
        // The app has the keyboard, and the shortcut works there too.
        <BoxKey name={shortcut} words="Stop it" onClick={isBack ? undefined : stop} />
      ) : asking ? (
        <>
          <BoxKey name="Y" words="Yes, start it" onClick={() => asking.answer(true)} />
          <BoxKey name="N" words="No" onClick={no} />
        </>
      ) : (
        <>
          <BoxKey name="Enter" words={isStarting ? "It starts" : "Start"} busy={isStarting} onClick={isOpen && !isStarting ? start : undefined} />
          <BoxKey name="Esc" words="Not now" onClick={isStarting ? undefined : onNotNow} />
        </>
      )}
    </footer>
  );
}
