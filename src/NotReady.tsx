import { BigPicture } from "./BigPicture";
import { BoxKey } from "./BoxKey";
import { nothingElse } from "./lib/locks";
import { capital, inList } from "./lib/plans";
import { goOnInBox, type Plan } from "./planApi";
import { PlanTiles } from "./PlanTiles";
import { useKeys } from "./useKeys";
import { useNext } from "./useNext";
import { Wall } from "./Wall";
import { Words } from "./Words";
import "./styles/pixel-button.css";
import "./styles/panels.css";
import "./styles/home.css";
import "./styles/plan-ends.css";

const TITLE = "This plan isn't ready yet";

interface Props {
  plan: Plan;
  /** The plan to go on with meanwhile. Home if there's none. */
  next: Plan | undefined;
  /** The project's other plans. */
  others: Plan[];
  onNext: () => void;
}

/** Why a plan can't be tested yet, instead of its steps. They come back by themselves once Claude says it's ready. */
export function NotReady({ plan, others, next, onNext }: Props) {
  useKeys({ enter: onNext });
  return (
    <main className="home plan-end">
      <BigPicture behind={<Wall shows="wait" />} title={TITLE} words={<Words text={capital(plan.notReady)} />}>
        <div className="actions">
          <button type="button" className="pixel accent" title={next?.title} aria-keyshortcuts="Enter" onClick={onNext}>
            <span className="caps">{next ? "Go to the next plan" : "Go Home"}</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
        </div>
      </BigPicture>
      <PlanTiles plan={plan} next={next} none={nothingElse(others, "There's nothing else to test.")} onNext={onNext} />
    </main>
  );
}

/** The same, in the small box over the app. */
export function NotReadyBox({ plan, onClose }: { plan: Plan; onClose: () => void }) {
  const next = useNext(plan, true);
  const goOn = () => next && void goOnInBox(next);
  useKeys(next ? { enter: goOn, n: goOn } : null);
  return (
    <>
      <div className="middle">
        <Wall shows="wait" />
        <div className="now">
          <strong>Test plan</strong>
          <div className="what">
            <div className="all">
              <p>{TITLE}</p>
              <small>
                <Words text={capital(plan.notReady)} />
              </small>
              {next && <small>Next: {inList(next)}</small>}
            </div>
          </div>
        </div>
      </div>
      <footer>
        {next && <BoxKey name="Enter" words="Next plan" title={next.title} onClick={goOn} />}
        <BoxKey name="Esc" words="Close" onClick={onClose} />
      </footer>
    </>
  );
}
