import { useEffect, useRef } from "react";
import type { Listed, Running } from "./api";
import { AloneHere } from "./AloneHere";
import { ByYou } from "./By";
import { Commands } from "./Command";
import { StepDots } from "./dots";
import { ForOther } from "./ForOther";
import { numbersOf } from "./lib/numbers";
import { answerable, isAt, isTaken, placeOf, sectionOf, titleOf, whyWrong } from "./lib/plans";
import { forEachNote } from "./lib/shared";
import { withLive } from "./lib/live";
import { isNews, ranAt, withRun } from "./lib/testRun";
import { toRun } from "./lib/runs";
import { runningFor } from "./lib/version";
import { afterOf, shotsAt } from "./lib/shots";
import { isForOther } from "./lib/ways";
import { NoteCards } from "./NoteCards";
import { PageChip } from "./PageChip";
import { RanHere } from "./RanHere";
import { type Plan, type Step, takePicture } from "./planApi";
import type { Runs } from "./runApi";
import { RunsIn } from "./RunsIn";
import { SaidBy } from "./SaidBy";
import { StepFilm } from "./StepFilm";
import { StepParts } from "./StepParts";
import type { Alone } from "./useAlone";
import { useBeen } from "./useBeen";
import { useKeys } from "./useKeys";
import type { Needs } from "./useNeeds";
import { useLive } from "./useLive";
import { useNameOf } from "./useNameOf";
import { useNumbers } from "./useNumbers";
import { Words } from "./Words";

interface Props {
  plan: Plan;
  step: Step;
  /** The same step, for the note you're at if it checks several. */
  here?: Step;
  /** The note the step checks, or the one of them you're at. */
  checks: Listed | undefined;
  /** The project's. */
  notes: Listed[];
  /** The ones you made while testing the plan. */
  made: Listed[];
  /** The versions of the apps that are running. */
  running: Running[];
  /** How the plan's commands went. */
  runs: Runs | null;
  /** What they need before they run. */
  needs: Needs;
  change: (asked: Promise<void>) => Promise<boolean>;
  onRun: (command: string) => void;
  /** Space plays the videos, T takes you to the next place, and P takes a picture. */
  keys: boolean;
  onNote: (note: Listed) => void;
  onStep: (key: string) => void;
  /** To all that the test run filmed. */
  onRunPage?: (() => void) | undefined;
  /** Dogear does it by itself, or is about to. */
  alone?: Alone | undefined;
}

/** What a step says, and everything there is to know about it. */
export function StepWords(props: Props) {
  const { plan, step, here = step, checks, made, running, onNote, alone } = props;
  const app = useNameOf()(plan.project);
  const each = forEachNote(plan, step);
  const section = sectionOf(plan, step);
  const last = plan.before[here.key];
  const words = titleOf(step);
  const shown = each.flatMap((one) => (one.note ? whyWrong(plan, one, props.notes) : []));
  const cards = made.filter((it) => each.some((one) => isAt(one, it)) && !each.some((one) => one.note === it.id) && !shown.includes(it));
  const theirs = isForOther(plan, step);
  const yours = !theirs && !isTaken(plan);
  const ran = ranAt(plan.run, step);
  /** A run is over that did this step, and you haven't said how it went. */
  const news = !alone && ran && isNews(plan, here) ? ran : undefined;
  const end = useEnd(!!alone?.isOn);
  const live = useLive(!!alone?.isOn, plan);
  const all = numbersOf(plan.project, step, checks, running, plan);
  const numbered = live?.step === step.key ? withLive(all, live) : withRun(all, ran);
  const camera = {
    shots: shotsAt(step, numbered, plan.pictures[step.key] ?? []),
    take: (key: number) => props.change(takePicture(plan, step.key, afterOf(step, numbered, key))),
  };
  const numbers = useNumbers(plan.project, numbered, useBeen(plan, step), camera);
  const next = numbers.next;
  const keys = { ...(next && { t: () => numbers.press(next) }), ...(yours && step.kind === "step" && { p: numbers.takeNext }) };
  useKeys(props.keys ? keys : null);
  const runs = theirs ? null : props.runs;
  const place = [placeOf(plan, step), step.kind !== "ask" && section?.name].filter(Boolean).join(", ");
  const { other, versions } = runningFor(plan.project, plan.version, running);
  return (
    <>
      <div className="where">
        {step.kind === "stop" && <Label kind="stop" words="Stop" />}
        {step.kind === "ask" && <Label kind="ask" words="Claude asks" />}
        {step.kind === "step" && last && !(checks && answerable(checks)) && <Label kind="again" words="Test again" />}
        <small>{place}</small>
        <PageChip project={plan.project} name={step.page || plan.page} />
      </div>
      {words && (
        <h1 className={words.length > 90 ? "long" : undefined}>
          <Words text={words} />
        </h1>
      )}
      <SaidBy plan={plan} step={here} short={step.kind === "ask" && !isTaken(plan)} />
      {alone && <AloneHere alone={alone} app={app} live={live} />}
      {plan.run && news && <RanHere step={step} run={plan.run} ran={news} app={app} yours={yours} ref={end} />}
      {theirs && !plan.answers[step.key] && <ForOther plan={plan} />}
      {runs?.folder && toRun(step).length > 0 && <RunsIn plan={plan} runs={runs} change={props.change} />}
      {step.parts.length === 0 && <Commands commands={step.commands} from={1} numbers={numbers} />}
      {step.kind === "step" && !theirs && other && (
        <p className="update-first">
          This plan is for {plan.version}, and you&apos;re running {versions}.
        </p>
      )}
      {step.kind === "stop" && <p className="lead">Claude wants to hear from you before you go on.</p>}
      {step.again && (
        <section>
          <h2>Why again</h2>
          <p>{step.again}</p>
        </section>
      )}
      {plan.run && ran && !alone && <StepFilm key={step.key} plan={plan} run={plan.run} ran={ran} change={props.change} onAll={() => props.onRunPage?.()} />}
      <StepParts {...props} runs={runs} here={here} numbers={numbers} yours={yours} ran={news} live={live} />
      {last && (
        <section>
          <h2>
            <ByYou project={plan.project} by={last.by} you="What you said last time" other={(name) => <>What {name} said last time</>} />
            {last.version && last.version !== plan.version && `, in ${last.version}`}
          </h2>
          <p>{last.text || { done: "It was fine.", wrong: "It was wrong.", skipped: "Skipped." }[last.verdict]}</p>
        </section>
      )}
      {cards.length > 0 && (
        <section>
          <h2>{plan.shared ? (cards.length === 1 ? "A note from here" : "Notes from here") : cards.length === 1 ? "A note you made here" : "Notes you made here"}</h2>
          <NoteCards notes={cards} onNote={onNote} />
        </section>
      )}
      {section?.about && step.kind !== "ask" && (
        <section className="about">
          <h2>About this part</h2>
          <p>{section.about}</p>
        </section>
      )}
    </>
  );
}

/** Once the run is over, the page goes to what says so, as you can have gone down to the lines meanwhile. */
function useEnd(isOn: boolean) {
  const box = useRef<HTMLElement>(null);
  const was = useRef(isOn);
  useEffect(() => {
    if (was.current && !isOn) void box.current?.scrollIntoView({ block: "center" });
    was.current = isOn;
  }, [isOn]);
  return box;
}

const Label = ({ kind, words }: { kind: "stop" | "ask" | "again"; words: string }) => (
  <span className={`status is-${kind}`}>
    <StepDots kind={kind} /> <span className="caps">{words}</span>
  </span>
);
