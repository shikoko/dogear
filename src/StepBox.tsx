import { useState } from "react";
import * as api from "./api";
import { BoxAlone, BoxAloneKeys } from "./BoxAlone";
import { BoxCommands } from "./BoxCommands";
import { BoxKey } from "./BoxKey";
import { ImageDots, PartDots } from "./dots";
import { ForOther } from "./ForOther";
import { ItsNotes, noteKeys } from "./ItsNotes";
import { address } from "./lib/address";
import { copyText } from "./lib/clipboard";
import { toChoose } from "./lib/each";
import { numbersOf } from "./lib/numbers";
import { isElsewhere, nextToRun, toRun } from "./lib/runs";
import { runIfSeen } from "./lib/runIfSeen";
import { answerable, copyResults, goOnWithout, hasFix, inList, isTold, left, placeOf, sectionOf, stepsToSee, titleOf, waitsForOthers } from "./lib/plans";
import { eachToSee, startOf, tickSays, toTick, wholeOf, wrongSays } from "./lib/shared";
import { afterOf, shotsAt } from "./lib/shots";
import { goThere, says, type Way, wayAt } from "./lib/there";
import { withLive } from "./lib/live";
import { isNews, ranAt, withRun } from "./lib/testRun";
import { runningFor } from "./lib/version";
import { isForOther, sayingYes } from "./lib/ways";
import { MadeHere } from "./MadeHere";
import { NoKeys } from "./NoKeys";
import { type Answer, answerStep, backToApp, goOnInBox, goToStep, type Plan, takePicture, writeOnStep, wrongAsNoted } from "./planApi";
import { RanHere } from "./RanHere";
import { Reply } from "./Reply";
import { StepBoxParts } from "./StepBoxParts";
import { StepBoxTop } from "./StepBoxTop";
import { useAlone } from "./useAlone";
import { useBeen } from "./useBeen";
import { useKeys } from "./useKeys";
import { useLive } from "./useLive";
import { useNameOf } from "./useNameOf";
import { useNeeds } from "./useNeeds";
import { useNext } from "./useNext";
import { useNumbers } from "./useNumbers";
import { useRuns } from "./useRuns";
import { Wall } from "./Wall";
import { StillAtIt } from "./WhoTests";
import { Words } from "./Words";
import "./styles/step-box.css";

interface Props {
  plan: Plan;
  /** The note that the step checks, or the one of them you're at. */
  checks: api.Listed | null;
  /** All of them, if it checks several. */
  notes?: api.Listed[];
  /** The ones you made at the step that nobody has fixed yet. */
  made?: api.Listed[];
  /** The version of the plan's app, if that's in front and says it. */
  version: string;
  /** What gives the box the keyboard back. Empty if nothing does. */
  shortcut: string;
  /** The apps that are running and tell Dogear about themselves. */
  running: api.Running[];
  /** What you typed as an answer and haven't saved. */
  draft: string | undefined;
  onDraft: (text: string) => void;
  /** There was something left when the box opened, so the end is news. */
  fresh: boolean;
  /** Reads the plan again. */
  onChanged: () => Promise<void>;
  onClose: () => void;
}

/** The step you're on, in the small box over the app. Every key does what it says at the bottom. */
export function StepBox({ plan, checks, notes = [], made = [], version, shortcut, running, draft, onDraft, fresh, onChanged, onClose }: Props) {
  const [problem, setProblem] = useState("");
  const [copied, setCopied] = useState(false);
  /** The app was asked to take you there, and hasn't answered. */
  const [going, setGoing] = useState(false);
  const { runs, start: runOne } = useRuns(plan);
  const steps = stepsToSee(plan);
  /** The step for the note you're at, if it checks several. */
  const here = eachToSee(plan).find((it) => it.key === plan.on);
  const step = here && wholeOf(plan, here);
  /** Somebody else does it, so there's only its name and a way past it. */
  const theirs = !!step && isForOther(plan, step);
  const { needs, start } = useNeeds(plan.project, theirs ? undefined : step, runs, runOne);
  const at = step ? steps.indexOf(step) : steps.length;
  const back = steps[at - 1];
  const later = steps[at + 1];
  const after = later ? startOf(plan, later).key : left(plan) === 0 ? "" : undefined;
  const fix = !!here && (here.of > 1 ? hasFix(plan, here, notes) : !!checks && answerable(checks));
  const file = checks && (checks.note.markedPicture || checks.note.picture);
  const picture = checks && file ? address(checks, file) : "";
  // The way through a menu, what to do beside its command, and several notes take the box's whole width. The picture is small then.
  const large = picture && step && !theirs && step.of < 2 && step.parts.every((part) => ["wait", "see", "needs", "commit", "files", "message"].includes(part.what));
  const own = step?.kind === "step" && !theirs ? step : undefined;
  const { alone, ask } = useAlone(plan, own, running, change, true);
  const live = useLive(!!alone?.isOn, plan);
  /** Dogear has done it by itself, and you haven't said how it went. */
  const ran = own && here && !alone && isNews(plan, here) ? ranAt(plan.run, here) : undefined;
  const app = useNameOf()(plan.project);
  const all = step && !theirs ? numbersOf(plan.project, step, checks, running, plan) : [];
  const numbered = live?.step === step?.key && live ? withLive(all, live) : withRun(all, ran);
  const camera = {
    shots: step ? shotsAt(step, numbered, plan.pictures[step.key] ?? []) : [],
    take: async (key: number) => {
      if (step) await takePicture(plan, step.key, afterOf(step, numbered, key)).then(onChanged);
      return true;
    },
  };
  const numbers = useNumbers(plan.project, numbered, useBeen(plan, step), camera, setProblem);
  /** The plan to go on with from the end. Until Claude has the results, copying them is what's left to do. */
  const nextPlan = useNext(plan, !step);
  const waits = waitsForOthers(plan);
  const goesOn = !!nextPlan && (isTold(plan) || waits);
  const reply = draft ?? plan.answers[plan.on]?.text ?? "";

  async function change(asked: Promise<unknown>) {
    setProblem("");
    try {
      await asked;
      await onChanged();
      return true;
    } catch (reason) {
      setProblem(String(reason));
      return false;
    }
  }
  // A tick is for all the notes that are left.
  /** What's wrong is in the notes you made there. Once it's wrong, there's only more to say. */
  const saysWhy = made.length > 0 && !!here && plan.answers[here.key]?.verdict !== "wrong";
  const answer = (given: Answer) => here && void change(answerStep(plan, toTick(plan, here), given, true));
  const go = (key: string) => void change(goToStep(plan, key));
  const results = () => void change(copyResults(plan).then(() => setCopied(true)));
  const run = (text: string) => step && void change(start(step.key, text));
  const goOn = () => nextPlan && void goOnInBox(nextPlan).catch((reason: unknown) => setProblem(String(reason)));
  const said = () => answer(reply.trim() ? { verdict: "done", text: reply } : { verdict: "skipped" });

  const keys: Record<string, () => void> = {
    arrowleft: () => back && go(startOf(plan, back).key),
    arrowright: () => step && after !== undefined && go(after),
    ...noteKeys(plan, here, go),
  };
  numbered.slice(0, 9).forEach((_, index) => (keys[index + 1] = () => numbers.press(index + 1)));
  const { more } = numbers;
  if (more !== undefined) keys[0] = () => numbers.press(more);
  if (theirs) keys.enter = () => go(goOnWithout(plan, step));
  else if (step?.kind === "step") {
    if (step.asks) {
      keys.y = () => answer(sayingYes(true));
      keys.n = () => answer(sayingYes(false));
    } else keys.enter = () => answer({ verdict: "done" });
    keys.w = () => void change(saysWhy && here ? wrongAsNoted(plan, here.key) : writeOnStep());
    keys.p = numbers.takeNext;
    if (ask) keys.a = ask;
  } else {
    keys.enter = goesOn ? goOn : results;
    if (step) keys.g = () => answer({ verdict: "done" });
    else if (goesOn) keys.c = results;
    if (nextPlan) keys.n = goOn;
  }
  /** T goes to the next place that the step has, or else to where you made the note. */
  const next = numbers.next;
  const toNote = step && !theirs ? wayAt(step, checks, running) : undefined;
  const way = next === undefined ? toNote : numbers.way(next);
  // After the last thing to do here you're in the app, and the box is in the way.
  const isLast = numbered.length + (step ? toRun(step).length : 0) <= (next === undefined ? 0 : 1);
  async function take(there: Way) {
    if (going) return;
    setProblem("");
    setGoing(there.goes);
    try {
      await (there.goes ? goThere(there, !isLast) : copyText(there.command));
      if (isLast) onClose();
      else if (!there.goes) await backToApp();
    } catch (reason) {
      setProblem(String(reason));
    }
    setGoing(false);
  }
  if (next !== undefined) keys.t = () => numbers.press(next, isLast ? onClose : undefined);
  else if (toNote) keys.t = () => void take(toNote);
  // Enter never runs anything.
  const command = step && !theirs ? nextToRun(runs, step) : undefined;
  if (command !== undefined) keys.r = () => runIfSeen(() => run(command));
  const { asking } = numbers;
  const yes = () => asking?.answer(true);
  const no = () => asking?.answer(false);
  useKeys(alone ? null : asking ? { y: yes, n: no, escape: no } : keys);

  const place = !step ? "Test plan" : step.kind === "stop" ? "Stop" : placeOf(plan, step) || sectionOf(plan, step)?.name || "Test plan";
  const words = step ? titleOf(step) : waits ? "You're done with this one" : "That's the whole plan";
  const branch =
    runs && step && !theirs && toRun(step).length > 0 && isElsewhere(runs, plan) && `The code is on ${runs.branch}, and the plan is for ${plan.branch}.`;
  /** The version of the plan's app, also if another one is in front. */
  const yours = runningFor(plan.project, plan.version, version ? [{ project: plan.project, version }] : running);
  const other = yours.other && `${version ? "This is" : "You're running"} ${yours.versions}, and the plan is for ${plan.version}.`;
  const folder = runs?.problem && step && !theirs && toRun(step).length > 0 && "Commands can't run now. Open the notebook to see why.";
  const alert = problem || needs.refused() || folder || branch || other;
  // With a place to go to and more to say than Done, Esc has no words, and with several notes P has none either.
  const full = !!way && step?.kind === "step" && !!(step.asks || step.note);
  const crowded = full && step.of > 1;
  return (
    <>
      <div className="middle">
        {!step && <Wall shows="tick" draws={fresh} />}
        {large && (
          <div className="window">
            <img src={picture} alt="The window when you made this note" />
            <em>
              <span className="caps">{fix ? "Before" : "Your note"}</span>
            </em>
          </div>
        )}
        <div className={step?.kind === "stop" ? "now is-stop" : "now"}>
          <StepBoxTop plan={plan} step={step} place={place} live={live} onAlone={alone ? undefined : keys.a} />
          <div className={words.length > (large ? 60 : 110) ? "what long" : "what"}>
            {/* The box gets as tall as this (useFit.ts). */}
            <div className="all">
              <p>
                <Words text={words} />
              </p>
              {step?.again && <small>{step.again}</small>}
              {!step && !copied && waits && (
                <small>
                  <StillAtIt plan={plan} />
                </small>
              )}
              {!step && !copied && !waits && toChoose(plan).length > 0 && (
                <small>You don&apos;t all agree on it. Choose in the notebook which answers count.</small>
              )}
              {copied && <small role="status">Copied. Paste it to Claude.</small>}
              {nextPlan !== undefined && <small>{nextPlan ? `Next: ${inList(nextPlan)}` : "There's nothing else to test now."}</small>}
              {theirs && <ForOther plan={plan} />}
              {alone && <BoxAlone alone={alone} app={app} live={live} />}
              {ran && plan.run && step && <RanHere step={step} run={plan.run} ran={ran} app={app} yours inBox />}
              {step && !theirs && (
                <StepBoxParts step={step} alone={alone} ran={ran} live={live} checks={step.of > 1 ? null : checks} picture={large ? "" : picture} numbers={numbers} runs={runs} needs={needs} onRun={run} />
              )}
              {here && here.of > 1 && <ItsNotes plan={plan} here={here} notes={notes} fixes onStep={go} />}
              {!theirs && <MadeHere notes={made} />}
            </div>
          </div>
          {step?.kind === "ask" && !theirs && <Reply key={step.key} text={reply} onText={onDraft} onSend={said} />}
          {step?.parts.length === 0 && !theirs && <BoxCommands commands={step.commands} from={1} numbers={numbers} />}
          {asking && (
            <div className="part asks" role="alert">
              <PartDots kind="asks" small />
              <p>
                <Words text={asking.words} />
              </p>
            </div>
          )}
        </div>
      </div>
      {alone ? (
        <BoxAloneKeys alone={alone} shortcut={shortcut}>
          {alert && <span role="alert">{alert}</span>}
        </BoxAloneKeys>
      ) : asking ? (
        <footer>
          {alert && <span role="alert">{alert}</span>}
          <NoKeys shortcut={shortcut} />
          <BoxKey name="Y" words="Yes" onClick={yes} />
          <BoxKey name="N" words="No" onClick={no} />
        </footer>
      ) : (
        <footer className={[way && "full", numbers.taking && "taking"].filter(Boolean).join(" ")}>
          {alert && <span role="alert">{alert}</span>}
          {/* The app has them for the picture, and the box gets them back by itself. */}
          {!numbers.taking && <NoKeys shortcut={shortcut} />}
          {theirs && <BoxKey name="Enter" words="Go on without it" onClick={keys.enter} />}
          {step?.kind === "step" && !theirs && (
            <>
              {step.asks ? (
                <>
                  <BoxKey name="Y" words="Yes" onClick={keys.y} />
                  <BoxKey name="N" words="No" onClick={keys.n} />
                </>
              ) : (
                <BoxKey name="Enter" words={here ? tickSays(plan, here, fix, true) : "Done"} onClick={keys.enter} />
              )}
              <BoxKey name="W" words={wrongSays(step, fix, true)} title={saysWhy ? "Your notes say why" : undefined} onClick={keys.w} />
              <BoxKey name="P" words={crowded ? <ImageDots /> : "Picture"} label={crowded ? "Picture" : undefined} title="Take a picture of the app and keep it at this step" busy={numbers.taking} onClick={keys.p} />
            </>
          )}
          {step?.kind === "ask" && <BoxKey name={reply.trim() ? "Enter" : ""} words={reply.trim() ? "Next" : "Skip it"} onClick={said} />}
          {goesOn && <BoxKey name="Enter" words="Next plan" title={nextPlan.title} onClick={goOn} />}
          {(!step || step.kind === "stop") && <BoxKey name={goesOn ? "C" : "Enter"} words={goesOn && copied ? "Copy again" : "Copy results"} onClick={results} />}
          {nextPlan && !goesOn && <BoxKey name="N" words="Next plan" title={nextPlan.title} onClick={goOn} />}
          {step?.kind === "stop" && <BoxKey name="G" words="Go on" onClick={keys.g} />}
          {way && <BoxKey name="T" words={says(way)} busy={going || (next !== undefined && numbers.went(next) === "running")} onClick={keys.t} />}
          <BoxKey name="Esc" words={full ? "" : "Close"} label={full ? "Close" : undefined} onClick={onClose} />
          <span className="end">
            <BoxKey name="←" label="Back" onClick={back && keys.arrowleft} />
            <BoxKey name="→" label="Next step" onClick={step && after !== undefined ? keys.arrowright : undefined} />
          </span>
        </footer>
      )}
    </>
  );
}
