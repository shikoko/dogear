import { useState } from "react";
import { Crumb } from "./Crumb";
import { FilmDots, PlanDots, PlayDots, RunningDots, StepDots, StopDots } from "./dots";
import { allOf, isGoing, onceIn, partedIn, wrongIn } from "./lib/testRun";
import { isTaken, stateOf, stepsToSee } from "./lib/plans";
import { startOf } from "./lib/shared";
import type { Plan, Step } from "./planApi";
import { RanTile } from "./RanTile";
import { startTestRun, stopTestRun, type TestRun } from "./testRunApi";
import { ToRunRow } from "./ToRunRow";
import { useKeys } from "./useKeys";
import { useNameOf } from "./useNameOf";
import "./styles/list-page.css";
import "./styles/panels.css";
import "./styles/pixel-button.css";
import "./styles/test-run.css";

interface Props {
  plan: Plan;
  change: (asked: Promise<void>) => Promise<boolean>;
  /** To the step, where you say how it went. */
  onStep: (step: Step) => void;
}

/** A test run: what it will do, then each step as it's filmed, and then all the films. */
export function TestRunPage({ plan, change, onStep }: Props) {
  const app = useNameOf()(plan.project);
  /** You want another one. You see what it does first, as the plan can be another one by now. */
  const [again, setAgain] = useState(false);
  const run = again && !isGoing(plan.run) ? undefined : plan.run;
  const { runs } = partedIn(plan);
  const isOn = isGoing(run);
  /** Somebody else is testing it, so you only look. */
  const yours = !isTaken(plan);
  const at = runs.findIndex((step) => step.key === run?.on) + 1;
  const sections = plan.sections.map((section) => ({ section, steps: onceIn(plan, section) })).filter((it) => it.steps.length > 0);
  const canStart = !run && yours && runs.length > 0;
  const start = async () => {
    if (await change(startTestRun(plan, allOf(plan)))) setAgain(false);
  };
  /** The first one that you haven't said anything about. */
  function goThrough() {
    const steps = stepsToSee(plan);
    const first = steps.find((step) => stateOf(plan, step) === "open") ?? steps[0];
    if (first) onStep(startOf(plan, first));
  }
  useKeys(canStart ? { enter: () => void start() } : run && !isOn ? { enter: goThrough } : null);
  return (
    <>
      <Crumb
        back={again && !run ? { to: "The films", onBack: () => setAgain(false) } : undefined}
        title={<h1>{!run ? (again ? "Run them again" : "Run them without you") : isOn ? "The run goes on" : "The run is over"}</h1>}
      >
        {canStart && (
          <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={() => void start()}>
            <PlayDots /> <span className="caps">Start the run</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
        )}
        {isOn && (
          <button type="button" className="pixel" onClick={() => void change(stopTestRun())}>
            <StopDots /> <span className="caps">Stop it</span>
          </button>
        )}
        {run && !isOn && yours && (
          <button type="button" className="pixel" onClick={() => setAgain(true)}>
            <FilmDots /> <span className="caps">Run it again</span>
          </button>
        )}
        {run && !isOn && (
          <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={goThrough}>
            <PlanDots small /> <span className="caps">Go through them</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
        )}
      </Crumb>
      <main className="list-page test-run">
        {!run && <Before plan={plan} app={app} />}
        {run && isOn && (
          <p className="about-run">
            It&apos;s at step {Math.max(at, 1)} of {runs.length}. Leave {app} in front, and don&apos;t touch it.
          </p>
        )}
        {run && !isOn && <After plan={plan} run={run} app={app} at={at} />}
        {sections.map(({ section, steps }, index) => (
          <section className="panel" key={index}>
            {(section.name || sections.length > 1) && (
              <h2>
                {section.name || "First"}
                {run && isOn && steps.some((step) => step.key === run.on) && <RunningDots small />}
              </h2>
            )}
            {run ? (
              <div className="ran">
                {steps.map((step) => (
                  <RanTile key={step.key} step={step} run={run} onOpen={() => onStep(startOf(plan, step))} />
                ))}
              </div>
            ) : (
              <ol className="to-run">
                {steps.map((step) => (
                  <ToRunRow key={step.key} step={step} />
                ))}
              </ol>
            )}
          </section>
        ))}
      </main>
    </>
  );
}

const count = (steps: number) => (steps === 1 ? "1 step" : `${steps} steps`);

/** What it will do. */
function Before({ plan, app }: { plan: Plan; app: string }) {
  const { runs, skipped } = partedIn(plan);
  if (runs.length === 0) return <p className="about-run">There&apos;s nothing in these steps that Dogear can do by itself. They all need your hands.</p>;
  return (
    <p className="about-run">
      Dogear does {skipped.length === 0 ? `the ${count(runs.length)}` : `${runs.length} of the ${count(runs.length + skipped.length)}`} in {app} and films each one.{" "}
      {skipped.length > 0 && `The other ${skipped.length === 1 ? "one needs" : `${skipped.length} need`} your hands. `}
      You say afterwards what passed.
      {plan.run && " The films of the last run go away."}
    </p>
  );
}

const CUT = { closed: "closed", hung: "stopped answering" };

/** What happened, in a few words. */
function After({ plan, run, app, at }: { plan: Plan; run: TestRun; app: string; at: number }) {
  const { skipped } = partedIn(plan);
  const wrong = run.steps.filter((ran) => wrongIn(ran).length + ran.wrong > 0).length;
  const why = run.cut === "stopped" ? "You stopped it" : run.cut === "quit" ? "Dogear was closed" : run.cut && `${app} ${CUT[run.cut]}`;
  return (
    <p className="about-run how-it-went">
      <span>{count(run.steps.length)} ran</span>
      {wrong > 0 && (
        <span className="is-wrong">
          <StepDots kind="wrong" small /> Something went wrong in {count(wrong)}
        </span>
      )}
      {why && (
        <span className="is-wrong">
          <StepDots kind="stop" small /> {why}
          {at > 0 && ` at step ${at}`}
        </span>
      )}
      {skipped.length > 0 && (
        <span>
          <StepDots kind="skipped" small /> {skipped.length} left for you
        </span>
      )}
    </p>
  );
}
