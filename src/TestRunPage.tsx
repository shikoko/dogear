import { useState } from "react";
import type { Running } from "./api";
import { BeforeRun } from "./BeforeRun";
import { Crumb } from "./Crumb";
import { FilmDots, PartDots, PlanDots, PlayDots, RunningDots, StepDots, StopDots } from "./dots";
import { allOf, askedFirst, commandsAt, doesIn, isGoing, isOpen, leftAt, ofRun, onceIn, partedIn, ranAt, wrongIn } from "./lib/testRun";
import { isTaken, stateOf, stepsToSee, titleOf } from "./lib/plans";
import { startOf } from "./lib/shared";
import { roundTheStory } from "./lib/story";
import type { Plan, Step } from "./planApi";
import { RanTile } from "./RanTile";
import { SureButtons, SureToRun } from "./SureToRun";
import { startTestRun, stopTestRun, type TestRun } from "./testRunApi";
import { NotRun } from "./ToRunRow";
import { useBack } from "./useBack";
import { useKeys } from "./useKeys";
import { useLive } from "./useLive";
import { useNameOf } from "./useNameOf";
import { useSure } from "./useSure";
import { Words } from "./Words";
import "./styles/list-page.css";
import "./styles/panels.css";
import "./styles/pixel-button.css";
import "./styles/test-run.css";

interface Props {
  plan: Plan;
  /** The apps that are running, and what they do for Dogear. */
  running: Running[];
  change: (asked: Promise<void>) => Promise<boolean>;
  /** To the step, where you say how it went. */
  onStep: (step: Step) => void;
}

/** A test run of the whole plan: what it will do, then each step as it's filmed, and then all the films. */
export function TestRunPage({ plan, running, change, onStep }: Props) {
  const app = useNameOf()(plan.project);
  const way = useBack();
  /** You want another one. You see what it does first, as the plan can be another one by now. */
  const [again, setAgain] = useState(false);
  const run = again && !isGoing(plan.run) ? undefined : plan.run;
  const does = doesIn(plan.project, running);
  const { runs, whole } = partedIn(plan, does);
  const isOn = isGoing(run);
  /** Somebody else is testing it, so you only look. */
  const yours = !isTaken(plan);
  const offers = !run && yours && runs.length > 0;
  const canStart = offers && isOpen(plan.project, running);
  const steps = stepsToSee(plan);
  /** You came from a step, so that's what the way back is called. */
  const at = plan.begun && way?.is === "plan" ? steps.findIndex((step) => step.key === plan.on || step.was.includes(plan.on)) + 1 : 0;
  const start = async () => {
    if (await change(startTestRun(plan, roundTheStory(plan.project, running, allOf(runs, does))))) setAgain(false);
  };
  const { press, asking, isStarting } = useSure(canStart ? askedFirst(plan.project, running, runs, does) : [], start);
  /** The first one that you haven't said anything about. */
  function goThrough() {
    const first = steps.find((step) => stateOf(plan, step) === "open") ?? steps[0];
    if (first) onStep(startOf(plan, first));
  }
  useKeys(asking ? null : canStart ? { enter: press } : run && !isOn ? { enter: goThrough } : null);
  const back = again && !run ? { to: "The films", onBack: () => setAgain(false) } : at > 0 && way ? { ...way, to: `Step ${at}` } : undefined;
  return (
    <>
      <Crumb back={back} title={<h1>{!run ? "Run the whole plan without you" : !isOn ? "The run is over" : run.back ? "Your story is coming back" : "The run goes on"}</h1>}>
        {asking && <SureButtons asking={asking} />}
        {offers && !asking && (
          <button type="button" className={whole.length > 0 ? "pixel accent" : "pixel"} aria-keyshortcuts="Enter" disabled={!canStart || isStarting} onClick={press}>
            <PlayDots /> <span className="caps">Start the run</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
        )}
        {isOn && !run?.back && (
          <button type="button" className="pixel" onClick={() => void change(stopTestRun())}>
            <StopDots /> <span className="caps">Stop it</span>
          </button>
        )}
        {run && !isOn && yours && (
          <button type="button" className="pixel" onClick={() => setAgain(true)}>
            <FilmDots /> <span className="caps">{run.part ? "Run the whole plan" : "Run it again"}</span>
          </button>
        )}
        {run && !isOn && (
          <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={goThrough}>
            <PlanDots small /> <span className="caps">Go through them</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
        )}
      </Crumb>
      <main className="list-page test-run">
        {asking && (
          <section className="panel" role="alert">
            <h2>Before it starts</h2>
            <SureToRun asking={asking} />
          </section>
        )}
        {run ? <Films plan={plan} run={run} app={app} onStep={onStep} /> : <BeforeRun {...{ plan, app, running, does, at, yours }} />}
      </main>
    </>
  );
}

/** During it, and after it. */
function Films({ plan, run, app, onStep }: { plan: Plan; run: TestRun; app: string; onStep: (step: Step) => void }) {
  const isOn = isGoing(run);
  const { does, shown, later, yours } = ofRun(plan, run);
  const at = does.findIndex((step) => step.key === run.on) + 1;
  const sections = plan.sections.map((section) => ({ section, steps: onceIn(plan, section).filter((step) => shown.includes(step)) })).filter((it) => it.steps.length > 0);
  const open = (step: Step) => onStep(startOf(plan, step));
  const live = useLive(isOn && !run.back, plan);
  /** What the run left out of a step that it did, until you've said how that went. */
  const leftOf = (step: Step) => (isOn || stateOf(plan, step) !== "open" ? [] : leftAt(step, ranAt(run, step)));
  const halves = shown.filter((step) => leftOf(step).length > 0).length;
  const isUnsaid = shown.some((step) => stateOf(plan, step) === "open");
  return (
    <>
      {isOn ? (
        <p className="about-run">
          {run.back ? `The steps are over. Leave ${app} open until your story is there.` : `It's at step ${Math.max(at, 1)} of ${does.length}. Leave ${app} in front, and don't touch it.`}
        </p>
      ) : (
        <>
          <After run={run} app={app} at={at} left={yours.length} halves={halves} />
          {isUnsaid && !isTaken(plan) && <p className="about-run">Dogear never says that a step is fine. Go through them, look at the films, and say Done or Wrong at each.</p>}
        </>
      )}
      {sections.map(({ section, steps }, index) => (
        <section className="panel" key={index}>
          {(section.name || sections.length > 1) && (
            <h2>
              {section.name || "First"}
              {isOn && !run.back && steps.some((step) => step.key === run.on) && <RunningDots small />}
            </h2>
          )}
          <div className="ran">
            {steps.map((step) => (
              <RanTile key={step.key} step={step} run={run} left={leftOf(step)} live={live} onOpen={() => open(step)} />
            ))}
          </div>
        </section>
      ))}
      <Left name="Left for you" why="The run skipped these, as Dogear can't do them by itself. Do them yourself, and say how each went." steps={yours} isYours app={app} onOpen={isOn ? undefined : open} />
      <Left name="Not run yet" why="You only ran one step. Dogear can do these too." steps={later} app={app} onOpen={isOn ? undefined : open} />
    </>
  );
}

interface LeftProps {
  name: string;
  why: string;
  steps: Step[];
  /** They're for your hands, and not only for another time. */
  isYours?: boolean;
  app: string;
  onOpen: ((step: Step) => void) | undefined;
}

/** Steps that it has no film of, as it didn't do them. */
function Left({ name, why, steps, isYours = false, app, onOpen }: LeftProps) {
  if (steps.length === 0) return null;
  return (
    <section className="panel">
      <h2>
        {name} <em>{steps.length}</em>
      </h2>
      <p className="about-run">{why}</p>
      <ol className="to-run">
        {steps.map((step) => (
          <li key={step.key}>
            <StepDots kind="skipped" small />
            <div>
              <p>
                <Words text={titleOf(step)} />
              </p>
              {isYours && commandsAt(step).length > 0 && <NotRun app={app} commands={commandsAt(step)} />}
            </div>
            {onOpen && (
              <button type="button" className="quiet" onClick={() => onOpen(step)}>
                <span className="caps">Go to the step</span>
              </button>
            )}
          </li>
        ))}
      </ol>
    </section>
  );
}

const count = (steps: number) => (steps === 1 ? "1 step" : `${steps} steps`);

const CUT = { closed: "closed", hung: "stopped answering" };

/** What happened, in a few words. */
function After({ run, app, at, left, halves }: { run: TestRun; app: string; at: number; left: number; halves: number }) {
  const ran = run.steps.filter((it) => !run.of || run.of.includes(it.step));
  const wrong = ran.filter((it) => wrongIn(it).length + it.wrong > 0).length;
  const why = run.cut === "stopped" ? "You stopped it" : run.cut === "quit" ? "Dogear was closed" : run.cut && `${app} ${CUT[run.cut]}`;
  return (
    <p className="about-run how-it-went">
      <span className="is-right">
        <StepDots kind="done" small /> {count(ran.length)} ran
      </span>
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
      {left > 0 && (
        <span>
          <StepDots kind="skipped" small /> {left} left for you
        </span>
      )}
      {halves > 0 && (
        <span className="is-left">
          <PartDots kind="do" small /> A part of {count(halves)} is left for you
        </span>
      )}
    </p>
  );
}
