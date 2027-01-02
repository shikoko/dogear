import type { ReactNode } from "react";
import type { Listed } from "./api";
import { BoxCommands } from "./BoxCommands";
import { BoxRuns } from "./BoxRuns";
import { PartDots } from "./dots";
import { capital, keyAt, linesOf, numberedIn, onlyWait } from "./lib/plans";
import { waitIn } from "./lib/live";
import { runOf, toRun } from "./lib/runs";
import { didIn, isYours } from "./lib/testRun";
import { MenuPath } from "./MenuPath";
import { NeedLines } from "./NeedLines";
import type { Part, Step } from "./planApi";
import type { Runs } from "./runApi";
import { Should } from "./Should";
import { ShotRow } from "./Shots";
import type { Live, RanStep } from "./testRunApi";
import type { Alone } from "./useAlone";
import type { Needs } from "./useNeeds";
import type { Numbers } from "./useNumbers";
import { WaitNow } from "./WaitNow";
import { Words } from "./Words";

interface Props {
  step: Step;
  checks: Listed | null;
  /** The note's picture, if it isn't in the box already. */
  picture: string;
  numbers: Numbers;
  runs: Runs | null;
  needs: Needs;
  onRun: (command: string) => void;
  /** Dogear does the step by itself, or is about to, and leaves some of its lines to you. */
  alone?: Alone | undefined;
  /** What the run did there, if it's over and you haven't said how it went. */
  ran?: RanStep | undefined;
  /** What it does there right now. */
  live?: Live | undefined;
}

/** What a step takes, in the small box: what to do with its command beside it, what you should see, and your note. */
export function StepBoxParts({ step, checks, picture, numbers, runs, needs, onRun, alone, ran, live }: Props) {
  // What a command says while it runs, or when it failed, takes the place of what you should see after it.
  const isOn = toRun(step).some((command) => ["running", "failed"].includes(runOf(runs, step, command)?.state ?? ""));
  // The wait is beside the step's number, and what a command needed is over once it has started.
  const isLeft = (part: Part) => part !== onlyWait(step) && !(isOn && part.what === "see") && !(part.need && needs.isOver(part.need));
  const lines = linesOf(step).flatMap((line) => {
    const [first, ...rest] = line.filter(isLeft);
    return first ? [[first, ...rest] as [Part, ...Part[]]] : [];
  });
  const isLeftOut = (line: [Part, ...Part[]]) => (alone ? isYours(line, alone.does) : !!ran && isYours(line, didIn(ran)));
  const left = alone ? "is-yours" : "is-left";
  return (
    <>
      {step.parts.length > 0 && step.commands.length > 0 && (
        <div className="part run">
          <PartDots kind="run" small />
          <div>
            <BoxCommands commands={step.commands} from={1} numbers={numbers} />
          </div>
        </div>
      )}
      {lines.map((line, index) => (
        <Line key={index} line={line} from={keyAt(step, line[0])} numbers={numbers} needs={needs} left={isLeftOut(line) ? left : ""} wait={waitIn(step, line[0], live)}>
          <BoxRuns commands={line.filter((part) => part.what === "run").flatMap((part) => part.commands)} step={step} runs={runs} needs={needs} onRun={onRun} />
        </Line>
      ))}
      <ShotRow pictures={numbers.shots(0)} />
      {step.asks && (
        <div className="part asks">
          <PartDots kind="asks" small />
          <p>
            <Words text={step.asks} />
          </p>
        </div>
      )}
      {checks && (
        <div className="yours">
          {picture && <img src={picture} alt="The window when you made this note" />}
          <p>
            <span>{checks.note.text}</span>
            {picture && checks.note.fix && <small>{checks.note.fix}</small>}
          </p>
        </div>
      )}
    </>
  );
}

interface LineProps {
  line: [Part, ...Part[]];
  from: number;
  numbers: Numbers;
  needs: Needs;
  /** How it looks if a run leaves it to you. */
  left: string;
  /** How long it still takes, if it's a wait and a run is at it. */
  wait: ReturnType<typeof waitIn>;
  /** The commands that Dogear can run. */
  children: ReactNode;
}

function Line({ line, from, numbers, needs, left, wait, children }: LineProps) {
  const [first, ...others] = line;
  const { what, menu, commands, new: isNew } = first;
  const has = (kind: Part["what"]) => line.some((part) => part.what === kind && part.commands.length > 0);
  const kind = what !== "do" ? what : has("do") || has("run") ? "run" : has("there") ? "there" : "do";
  // They have one number after another, as nothing else in a line has any.
  const texts = [first, ...others.filter((part) => part.what === "there" || part.what === "picture")].flatMap(numberedIn);
  return (
    <div className={[["menu", "wait", "see", "needs"].includes(what) ? "part" : "part run", left].filter(Boolean).join(" ")}>
      <PartDots kind={kind} small />
      {what === "menu" ? (
        <MenuPath menu={menu} />
      ) : what === "needs" ? (
        <div>
          <NeedLines parts={line} needs={needs} />
        </div>
      ) : (
        <div>
          {what === "commit" && commands.length > 0 && <p>{isNew ? "On a new branch" : "On this branch"}</p>}
          {line
            .filter((part) => part.text && part.what !== "check")
            .map((part, index) => (
              <p key={index}>
                <Words text={capital(part.text)} />
              </p>
            ))}
          {what !== "run" && <BoxCommands commands={texts} from={from} numbers={numbers} />}
          <WaitNow wait={what === "wait" ? wait : undefined} />
          <Should part={first} check={numbers.check(from)} />
          {children}
        </div>
      )}
    </div>
  );
}
