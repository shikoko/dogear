import { useState } from "react";
import type { Listed, Running } from "./api";
import { AnswerBar } from "./AnswerBar";
import { Archived } from "./Archived";
import { ForOtherBar } from "./ForOther";
import { toChoose } from "./lib/each";
import { nothingElse } from "./lib/locks";
import { checkedAt, copyResults, draftAt, goOnWithout, hasFix, isApart, isTaken, isWaiting, left, madeOn, notedAt, stepsToSee, wentBack } from "./lib/plans";
import { nextToRun } from "./lib/runs";
import { runIfSeen } from "./lib/runIfSeen";
import { eachOf, eachToSee, startOf, tickedIn, toTick, toUndo, wholeOf } from "./lib/shared";
import { wayAt } from "./lib/there";
import { isForOther, sayingYes } from "./lib/ways";
import type { Round } from "./lib/rounds";
import { noteKeys } from "./ItsNotes";
import { NotReady } from "./NotReady";
import { type Answer, answerStep, deletePlan, endPlan, goToStep, handBack, type Plan, putPlanBack, setTesters, startPlan, type Step, wrongAsNoted, wrongAtStep } from "./planApi";
import { PlanBar } from "./PlanBar";
import { PlanEnd } from "./PlanEnd";
import { PlanIntro } from "./PlanIntro";
import { Reply } from "./Reply";
import { Settle } from "./Settle";
import { SoFar } from "./SoFar";
import { StepList } from "./StepList";
import { StepWords } from "./StepWords";
import { TakeMeThere } from "./TakeMeThere";
import { Taken, TakenBar } from "./Taken";
import { useKeys } from "./useKeys";
import { useNeeds } from "./useNeeds";
import { useRuns } from "./useRuns";
import { useSameStep } from "./useSameStep";
import "./styles/open-note.css";
import "./styles/plan.css";

interface Props {
  plan: Plan;
  /** The project's other plans, without the ones in a round. */
  others: Plan[];
  /** The ones that replace it, if it's in the archive. */
  newer?: (Plan | Round)[];
  /** The round it's in, if it's in one. */
  round?: Round | undefined;
  onRound?: (round: Round) => void;
  /** The plan to go on with. */
  next?: Plan | undefined;
  /** Goes on with it, or to Home. */
  onNext: () => void;
  notes: Listed[];
  /** The versions of the apps that are running. */
  running: Running[];
  change: (asked: Promise<void>) => Promise<boolean>;
  onPlan: (plan: Plan) => void;
  onNote: (note: Listed) => void;
}

/** A test plan: its steps, and the one you're on. */
export function PlanPage({ plan, others, newer = [], round, onRound, next, onNext, notes, running, change, onPlan, onNote }: Props) {
  const [on, setOn] = useStep(plan, change);
  const waiting = isWaiting(plan);
  /** Somebody else is on it. You can still read it. */
  const taken = isTaken(plan) && !waiting;
  const [reading, setReading] = useState(false);
  const atTaken = taken && !reading;
  const [showsIntro, setIntro] = useIntro(plan, on === "", reading);
  const atIntro = showsIntro && !waiting && !taken;
  /** You're looking at a step of a plan that's in the archive. */
  const [inside, setInside] = useState(false);
  const atArchive = plan.archived && !inside;
  const [wrong, setWrong] = useState(false);
  /** The plan as it was when you copied the results. Any new answer makes them old. */
  const [copied, setCopied] = useState("");
  /** What you typed and haven't saved, by the steps' keys. */
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  /** You're at the steps that you don't all agree on. */
  const [settling, setSettling] = useState(toChoose(plan).length > 0);
  /** There was something left when you opened it, so its end is news. */
  const [fresh] = useState(left(plan) > 0);

  const { runs, start: run } = useRuns(plan);

  const steps = stepsToSee(plan);
  /** A page about the plan shows, and not a step or its end. */
  const isAbout = atIntro || waiting || atTaken || atArchive;
  const each = eachToSee(plan);
  /** The step you're on, for the note you're at if it checks several. */
  const here = isAbout ? undefined : (each.find((it) => it.key === on) ?? each.find((it) => it.was.includes(on)));
  const step = here && wholeOf(plan, here);
  const same = useSameStep(step);
  /** It's yours to answer. */
  const yours = !!step && !taken && !isForOther(plan, step);
  const theirs = !!step && !taken && !yours;
  const { needs, start } = useNeeds(plan.project, yours ? step : undefined, runs, run);
  const at = step ? steps.indexOf(step) : steps.length;
  const checks = here && checkedAt(plan, here, notes);
  const before = steps[at - 1];
  // The end is only there once every step has an answer, you ended the plan, or it's in the archive.
  const over = plan.ended || plan.archived || left(plan) === 0;
  const later = steps[at + 1];
  const after = later ? startOf(plan, later).key : over ? "" : undefined;
  const isCopied = copied === answersOf(plan);
  const atEnd = !isAbout && !step && !plan.unreadable;
  const settles = isApart(plan) && (settling || toChoose(plan).length > 0);
  // Before the first step is the page about the plan, unless it's over.
  const back = before ? () => go(startOf(plan, before).key) : over ? undefined : () => setIntro(true);

  function go(key: string) {
    setWrong(false);
    setIntro(false);
    setInside(key !== "");
    setOn(key);
  }

  /** Starts it. In a shared project the others can't answer it from then on, unless one of them was quicker. */
  async function begin(from?: number) {
    let yours = true;
    const asks = async () => void (yours = await startPlan(plan, from));
    if ((!plan.shared || (await change(asks()))) && yours) go(plan.on);
  }

  function answer(to: Step[], given: Answer | null, goOn: boolean) {
    setWrong(false);
    return change(answerStep(plan, to, given, goOn));
  }
  /** What you say about the step you're on. A tick is for all the notes that are left, and Undo takes that back. */
  const say = (given: Answer | null, goOn: boolean) =>
    here && void answer(given ? toTick(plan, here) : toUndo(plan, here), given, goOn);

  async function copy() {
    if (await change(copyResults(plan))) setCopied(answersOf(plan));
  }

  function end() {
    setWrong(false);
    void change(endPlan(plan, !plan.ended));
  }

  const noted = here ? notedAt(plan, here, notes) : [];
  const isWrong = !!here && plan.answers[here.key]?.verdict === "wrong";
  /** The notes you made there say why, so nothing has to be typed. */
  const sayWrong = () => (here && noted.length > 0 && !isWrong ? void change(wrongAsNoted(plan, here.key)) : setWrong(true));

  // What you said the last time is a start, if the question is asked again.
  const reply = draftAt(drafts, step) ?? plan.answers[on]?.text ?? plan.before[on]?.text ?? "";
  const done = () => say({ verdict: "done" }, true);
  const keys: Record<string, () => void> = {
    arrowleft: () => !atIntro && back?.(),
    arrowright: () => after !== undefined && step && go(after),
    ...noteKeys(plan, here, go),
  };
  if (atIntro) keys.enter = keys.arrowright = () => void begin();
  if (theirs) keys.enter = () => go(goOnWithout(plan, step));
  if (step?.kind === "stop" && yours) {
    keys.enter = () => void copy();
    keys.g = () => done();
  }
  if (step?.kind === "step" && yours) {
    if (step.asks) {
      keys.y = () => say(sayingYes(true), true);
      keys.n = () => say(sayingYes(false), true);
    } else keys.enter = () => done();
    keys.w = sayWrong;
    if (here && plan.answers[here.key]) keys["ctrl+z"] = () => say(null, false);
  }
  const toRun = step && nextToRun(runs, step);
  if (step && toRun !== undefined && yours) keys.r = () => runIfSeen(() => void change(start(step.key, toRun)));
  useKeys((wrong && !taken) || waiting || atTaken || plan.unreadable ? null : keys);

  const ofProject = notes.filter((it) => it.project === plan.project);
  return (
    <div className="plan">
      <PlanBar
        plan={plan}
        on={isAbout ? "" : on}
        heads={atIntro}
        // At the end, the button to end it is beside the results.
        ends={!plan.archived && !taken && (waiting || atIntro || !!step || plan.ended)}
        onHandBack={plan.held?.mine && left(plan) > 0 ? () => void change(handBack(plan)) : undefined}
        round={round}
        onRound={onRound}
        onStep={go}
        onEnd={end}
        onDelete={taken ? undefined : () => void change(deletePlan(plan))}
      />
      {waiting && <NotReady plan={plan} others={others} next={next} onNext={onNext} />}
      {atTaken && plan.held && (
        <Taken
          plan={plan}
          held={plan.held}
          others={others}
          next={next}
          onNext={onNext}
          onRead={() => setReading(true)}
          onTakeOver={() => void begin(plan.held?.number)}
        />
      )}
      {atIntro && <PlanIntro plan={plan} others={others} notes={notes} running={running} onStart={() => void begin()} onTesters={(testers) => void change(setTesters(plan, testers))} />}
      {atArchive && <Archived plan={plan} newer={newer} onPlan={onPlan} onRound={onRound} onPutBack={() => void change(putPlanBack(plan))} />}
      {atEnd && settles && <Settle plan={plan} change={change} onDone={() => setSettling(false)} />}
      {atEnd && !settles && (
        <PlanEnd
          plan={plan}
          notes={ofProject}
          next={next}
          none={nothingElse(others, "Everything is tested.")}
          fresh={fresh}
          copied={isCopied}
          onCopy={() => void copy()}
          onNext={onNext}
          onEnd={end}
          onBack={back}
          onNote={onNote}
          onSettle={isApart(plan) ? () => setSettling(true) : undefined}
        />
      )}
      {(step || (plan.unreadable && !atArchive)) && (
        <div className="both">
          <StepList
            plan={plan}
            // The ones of a round are on its page.
            others={others.filter((it) => !it.round)}
            notes={notes}
            on={on}
            copied={isCopied}
            onCopy={() => void copy()}
            onStep={go}
            // Ticking the step you're on goes to the next, as its button does.
            onTick={taken ? undefined : (it, ticked) => void answer(ticked ? toTick(plan, it) : tickedIn(plan, it), ticked ? { verdict: "done" } : null, ticked && it === step)}
            onPlan={onPlan}
          />
          <main className="open">
            <div className="body" key={`${same} words`}>
              {plan.unreadable && (
                <>
                  <h1>This plan can&apos;t be read</h1>
                  <p role="alert">{plan.unreadable}</p>
                </>
              )}
              {!plan.unreadable && step && (
                <StepWords
                  plan={plan}
                  step={step}
                  here={here}
                  checks={checks}
                  notes={notes}
                  made={madeOn(plan, notes)}
                  running={running}
                  runs={runs}
                  needs={needs}
                  change={change}
                  onRun={(command) => void change(start(step.key, command))}
                  keys={!wrong}
                  onNote={onNote}
                  onStep={go}
                />
              )}
              {step?.kind === "ask" && yours && (
                <Reply
                  text={reply}
                  onText={(text) => setDrafts({ ...drafts, [on]: text })}
                  onSend={() => say({ verdict: "done", text: reply }, true)}
                />
              )}
              {!plan.unreadable && step?.kind === "stop" && <SoFar plan={plan} notes={ofProject} onNote={onNote} />}
            </div>
            {taken && plan.held && step && (
              <TakenBar
                held={plan.held}
                onTakeOver={() => setReading(false)}
                onBack={back}
                onNext={after !== undefined ? () => go(after) : undefined}
              />
            )}
            {theirs && (
              <ForOtherBar
                onGoOn={() => go(goOnWithout(plan, step))}
                onBack={back}
                onNext={after !== undefined ? () => go(after) : undefined}
              />
            )}
            {!plan.unreadable && yours && here && (
              <AnswerBar
                key={`${same} answer`}
                plan={plan}
                step={here}
                fix={hasFix(plan, here, notes)}
                wrong={wrong}
                more={isWrong && noted.length > 0 && !(checks && wentBack(checks))}
                copied={isCopied}
                reply={reply}
                onAnswer={say}
                onWrong={(starts) => (starts ? sayWrong() : setWrong(false))}
                onSayWrong={async (text) => {
                  if (await change(wrongAtStep(plan, here.key, text))) setWrong(false);
                }}
                onCopy={() => void copy()}
                onBack={back}
                onNext={after !== undefined ? () => go(after) : undefined}
              >
                {step && <TakeMeThere way={wayAt(step, checks, running)} change={change} keys={!wrong} />}
              </AnswerBar>
            )}
          </main>
        </div>
      )}
    </div>
  );
}

/** Whether to show the page about the plan: until you begin, and when you go back to it. In a shared project you begin once
    nobody else can, so it also shows for one that somebody handed back. In one for everyone, others can. */
function useIntro(plan: Plan, atEnd: boolean, reading: boolean) {
  const [begun, setBegun] = useState(plan.begun);
  const free = plan.shared && !plan.held;
  const [wasFree, setWasFree] = useState(free);
  const [intro, setIntro] = useState(!plan.begun || (free && !plan.each));
  if (free !== wasFree) {
    setWasFree(free);
    setIntro(free && !reading);
  }
  if (plan.begun !== begun) {
    setBegun(plan.begun);
    // You began in the small box, or there's a new version. That one only gets its page now if you had nothing left to do.
    if (plan.begun || atEnd) setIntro(!plan.begun);
  }
  return [intro && left(plan) > 0 && !plan.ended && !plan.archived && !plan.unreadable, setIntro] as const;
}

/** The step that's showing. The small box over the app can move it too, so it follows the plan. */
function useStep(plan: Plan, change: Props["change"]) {
  const [on, setOn] = useState(plan.on);
  const [seen, setSeen] = useState(plan.on);
  /** Where you're going, until the plan says so too. Without it, a quick ← ← would jump back for a moment. */
  const [going, setGoing] = useState<string | null>(null);
  if (plan.on !== seen) {
    setSeen(plan.on);
    if (going === null || going === plan.on) setOn(plan.on);
  }
  function go(key: string) {
    setOn(key);
    setGoing(key);
    void change(goToStep(plan, key)).then(() => setGoing((now) => (now === key ? null : now)));
  }
  return [on, go] as const;
}

/** Changes when any answer does. */
const answersOf = (plan: Plan) =>
  JSON.stringify([plan.name, eachOf(plan).map((step) => [step.key, plan.answers[step.key]?.verdict, plan.answers[step.key]?.text])]);
