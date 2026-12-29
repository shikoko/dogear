import { type ReactNode, useState } from "react";
import { Steer } from "./AnswerBar";
import { BigPicture } from "./BigPicture";
import { LockDots } from "./dots";
import { howFar, ifTakenOver, nothingElse, sinceWhen } from "./lib/locks";
import { nameOf } from "./lib/plans";
import { Name } from "./Name";
import { type Held, nextInBox, type Plan, tryAgainInBox } from "./planApi";
import { PlanTiles } from "./PlanTiles";
import { useKeys } from "./useKeys";
import { Wall } from "./Wall";
import "./styles/pixel-button.css";
import "./styles/panels.css";
import "./styles/home.css";
import "./styles/plan-ends.css";
import "./styles/taken.css";

/** Who is on the plan, or took it over from you. */
const Who = ({ held }: { held: Held }) => (
  <>
    <Name person={held} /> {held.lost ? "took over this plan" : "is on this one"}
  </>
);

interface Props {
  plan: Plan;
  held: Held;
  /** The project's other plans. */
  others: Plan[];
  /** The next plan that nobody is on. Home if there's none. */
  next: Plan | undefined;
  onNext: () => void;
  onRead: () => void;
  onTakeOver: () => void;
}

/** Somebody else is on the plan, so its steps don't show until you ask for them. You can take it over if they left it. */
export function Taken({ plan, held, others, next, onNext, onRead, onTakeOver }: Props) {
  const [asking, setAsking] = useState(false);
  useKeys({ enter: () => (asking ? setAsking(false) : onNext()) });
  return (
    <main className="home plan-end">
      <BigPicture
        behind={<Wall shows="lock" />}
        title={
          asking ? (
            <>
              Take over from <Name person={held} />?
            </>
          ) : (
            <Who held={held} />
          )
        }
        words={asking ? ifTakenOver(plan, held) : held.lost ? "Your answers are still in it." : sinceWhen(held)}
      >
        <div className="actions">
          {asking ? (
            <>
              <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={() => setAsking(false)}>
                <span className="caps">Leave it</span> <kbd aria-hidden="true">Enter</kbd>
              </button>
              <button type="button" className="pixel" onClick={onTakeOver}>
                <span className="caps">Take over</span>
              </button>
            </>
          ) : (
            <>
              <button type="button" className="pixel accent" title={next?.title} aria-keyshortcuts="Enter" onClick={onNext}>
                <span className="caps">{next ? "Go to the next free plan" : "Go Home"}</span> <kbd aria-hidden="true">Enter</kbd>
              </button>
              <button type="button" className="pixel" onClick={onRead}>
                <span className="caps">Read it</span>
              </button>
              <button type="button" className="quiet" onClick={() => setAsking(true)}>
                Take over
              </button>
            </>
          )}
        </div>
      </BigPicture>
      <PlanTiles plan={plan} next={next} none={nothingElse(others, "There's nothing else to test.")} onNext={onNext} />
    </main>
  );
}

interface BarProps {
  held: Held;
  /** Back to the page about who is on it. */
  onTakeOver: () => void;
  onBack: (() => void) | undefined;
  onNext: (() => void) | undefined;
}

/** In the place of the answers, while you read somebody else's plan. */
export const TakenBar = ({ held, onTakeOver, onBack, onNext }: BarProps) => (
  <div className="answer">
    <div className="actions taken-bar">
      <LockDots />
      <span>
        <Name person={held} /> is on this plan. You can read it.
      </span>
      <span className="tail">
        <button type="button" className="quiet" onClick={onTakeOver}>
          Take over
        </button>
        <Steer onBack={onBack} onNext={onNext} />
      </span>
    </div>
  </div>
);

/** In the place of Fixed and Still wrong, for a note that somebody else is testing. */
export const TestedBy = ({ plan }: { plan: Plan }) =>
  plan.held && (
    <span className="tested-by">
      <LockDots />
      <span>
        <Name person={plan.held} /> is testing this, in {nameOf(plan)}.
      </span>
    </span>
  );

interface BoxProps {
  says: ReactNode;
  words: string;
  /** What Enter does, if there's anything. */
  enter?: { words: string; does: () => void } | undefined;
  onClose: () => void;
}

/** In the small box over the app, instead of a step. */
function LockedBox({ says, words, enter, onClose }: BoxProps) {
  useKeys(enter ? { enter: enter.does } : null);
  return (
    <>
      <div className="middle">
        <Wall shows="lock" />
        <div className="now locked">
          <strong>Test plan</strong>
          <div className="what">
            <div className="all">
              <p>{says}</p>
              <small>{words}</small>
            </div>
          </div>
        </div>
      </div>
      <footer>
        {enter && (
          <button type="button" className="switch" onMouseDown={(event) => event.preventDefault()} onClick={enter.does}>
            <kbd>Enter</kbd> {enter.words}
          </button>
        )}
        <button type="button" className="switch" onMouseDown={(event) => event.preventDefault()} onClick={onClose}>
          <kbd>Esc</kbd> Close
        </button>
      </footer>
    </>
  );
}

/** Somebody else is on the plan. `free` if there's another one to go on with. */
export const TakenBox = ({ plan, held, free, onClose }: { plan: Plan; held: Held; free: boolean; onClose: () => void }) => (
  <LockedBox
    says={<Who held={held} />}
    words={held.lost ? "Your answers are still in it." : howFar(plan, held)}
    enter={free ? { words: "Next free plan", does: () => void nextInBox() } : undefined}
    onClose={onClose}
  />
);

/** Nobody can say whether someone is on the plan. */
export const OfflineBox = ({ onClose }: { onClose: () => void }) => (
  <LockedBox
    says="No connection"
    words="Dogear can't tell whether someone is on this plan. You can go on with one that you've started."
    enter={{ words: "Try again", does: () => void tryAgainInBox() }}
    onClose={onClose}
  />
);
