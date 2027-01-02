import { useEffect, useRef } from "react";
import type { Listed } from "./api";
import { CopyButton } from "./CopyButton";
import { Crumb } from "./Crumb";
import { CopyDots, PartDots, StepDots } from "./dots";
import { Gits } from "./ForOther";
import { checkedAt, inList, kindOf, SAID, stateOf, stepsOf, wordsOf } from "./lib/plans";
import { when } from "./lib/notes";
import { onceEach, startOf, wholeKey } from "./lib/shared";
import { isForOther, isNeeded, treeOf } from "./lib/ways";
import type { Plan, Step } from "./planApi";
import { Thumbnail } from "./Thumbnail";
import { useKeys } from "./useKeys";
import { Twigs } from "./Ways";
import "./styles/list-page.css";
import "./styles/pixel-button.css";
import "./styles/steps-page.css";

interface Props {
  plan: Plan;
  notes: Listed[];
  /** The key of the step that's open. */
  on: string;
  /** What copying the results is called now. */
  copies: string;
  onCopy: () => void;
  onStep: (key: string) => void;
  /** Not for a plan that somebody else is on. */
  onTick: ((step: Step, ticked: boolean) => void) | undefined;
  /** To the step you were at. */
  onBack: () => void;
}

/** Every step of the plan, over the whole page. Opening one goes back to the plan, at that step. */
export function StepsPage({ plan, notes, on, copies, onCopy, onStep, onTick, onBack }: Props) {
  useKeys({ escape: onBack });
  const steps = stepsOf(plan);
  // What comes after a point to stop at waits until you go on.
  const stop = steps.findIndex((step) => step.kind === "stop" && stateOf(plan, step) === "open");
  const waits = new Set(stop < 0 ? [] : steps.slice(stop + 1).map((step) => step.key));
  const now = wholeKey(plan, on);
  const row = (step: Step) => (
    <Row
      key={step.key}
      plan={plan}
      step={step}
      checks={checkedAt(plan, step, notes)}
      open={step.key === now}
      waits={waits.has(step.key)}
      onOpen={() => onStep(startOf(plan, step).key)}
      onTick={onTick && ((ticked) => onTick(step, ticked))}
    />
  );
  const facts = [plan.version, when(plan.at)].filter(Boolean).join(", ");
  return (
    <>
      <Crumb back={{ to: inList(plan).replaceAll("`", ""), onBack }} title={<h1>All steps</h1>}>
        <button type="button" className="pixel" onClick={onCopy}>
          <CopyDots />
          <span className="caps" role="status">
            {copies}
          </span>
        </button>
      </Crumb>
      <main className="list-page steps-page">
        {(plan.branch || facts) && (
          <p className="facts">
            {plan.branch && <code title={plan.branch}>{plan.branch}</code>}
            {plan.branch && <CopyButton key={plan.branch} text={plan.branch} what="the branch's name" />}
            <small>{facts}</small>
          </p>
        )}
        {plan.sections.map(
          (section, index) =>
            section.steps.length > 0 && (
              <section key={index}>
                {section.name && <h2>{section.name}</h2>}
                <div className="rows">
                  <Twigs plan={plan} twigs={treeOf(onceEach(section.steps))} row={row} />
                </div>
              </section>
            ),
        )}
      </main>
    </>
  );
}

interface RowProps {
  plan: Plan;
  step: Step;
  checks: Listed | undefined;
  open: boolean;
  waits: boolean;
  onOpen: () => void;
  onTick: ((ticked: boolean) => void) | undefined;
}

function Row({ plan, step, checks, open, waits, onOpen, onTick }: RowProps) {
  const state = stateOf(plan, step);
  const row = useRef<HTMLDivElement>(null);
  useEffect(() => {
    // Newer browsers return a promise from this, which an effect must not return.
    if (open) void row.current?.scrollIntoView({ block: "nearest" });
  }, [open]);
  const kind = kindOf(plan, step);
  const words = wordsOf(step);
  const theirs = isForOther(plan, step);
  const says = (
    <>
      <StepDots kind={kind} /> <span>{words}</span>
      {step.parts.some((part) => part.what === "commit") && <PartDots kind="commit" small />}
      {theirs && <Gits plan={plan} />}
      {step.of > 1 && <small className="how-many">{step.of} notes</small>}
      {checks && <Thumbnail listed={checks} />}
    </>
  );
  // Whether it's yours to do depends on what you answer, so there's nothing to open yet.
  if (!isNeeded(plan, step)) {
    return (
      <div className={`step is-${kind}`} title={step.title ? step.text : words}>
        {says}
      </div>
    );
  }
  return (
    <div className="row" ref={row}>
      <button
        type="button"
        className={`step is-${kind}${waits && !open ? " waits" : ""}`}
        aria-current={open}
        aria-label={SAID[kind] ? `${SAID[kind]}: ${words}` : words}
        title={step.title ? step.text : words}
        onClick={onOpen}
      >
        {says}
      </button>
      {/* Over the light, so that it can be ticked without opening the step. What's wrong is only taken back in the step, and
          a question is answered there. */}
      {onTick && !theirs && step.kind === "step" && !step.asks && (state === "open" || state === "done") && (
        <button
          type="button"
          className="step-tick"
          aria-pressed={state === "done"}
          aria-label={`Tick: ${words}`}
          title={state === "done" ? "Take the tick away" : "Done"}
          onClick={() => onTick(state !== "done")}
        />
      )}
    </div>
  );
}
