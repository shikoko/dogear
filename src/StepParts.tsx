import { createContext, type ReactNode, useContext } from "react";
import type { Listed, Running } from "./api";
import { Commands } from "./Command";
import { CopyButton } from "./CopyButton";
import { PartDots, StepDots } from "./dots";
import { capital, keyAt, linesOf } from "./lib/plans";
import { waitIn } from "./lib/live";
import { didIn, isYours } from "./lib/testRun";
import { MenuPath } from "./MenuPath";
import { NeedLines } from "./NeedLines";
import { NoteAtStep } from "./NoteAtStep";
import { Places } from "./Places";
import type { Part, Plan, Step } from "./planApi";
import type { Runs } from "./runApi";
import { RunCards } from "./RunCard";
import { Should } from "./Should";
import { TakeButton, YourShots } from "./Shots";
import type { Live, RanStep } from "./testRunApi";
import { WaitNow } from "./WaitNow";
import type { Alone } from "./useAlone";
import type { Needs } from "./useNeeds";
import type { Numbers } from "./useNumbers";
import { Words } from "./Words";
import "./styles/step-parts.css";

interface Props {
  plan: Plan;
  step: Step;
  /** The same step, for the note you're at if it checks several. */
  here: Step;
  notes: Listed[];
  running: Running[];
  runs: Runs | null;
  needs: Needs;
  change: (asked: Promise<void>) => Promise<boolean>;
  onRun: (command: string) => void;
  /** The commands that the app runs, and the places it takes you to. */
  numbers: Numbers;
  /** It's yours to answer, so its pictures are too. */
  yours: boolean;
  /** Space plays the videos. */
  keys: boolean;
  onNote: (note: Listed) => void;
  onStep: (key: string) => void;
  /** Dogear does the step by itself, and leaves some of its lines to you. */
  alone?: Alone | undefined;
  /** What the run did there, if it's over and you haven't said how it went. */
  ran?: RanStep | undefined;
  /** What it does there right now. */
  live?: Live | undefined;
}

/** The line that's being drawn is one that Dogear leaves out of a run, or left out of the last one. */
const LeftOut = createContext<"now" | "done" | undefined>(undefined);

/** What a step takes, in the order it happens: what to do, the wait, what you should see, and your note about it. */
export function StepParts(props: Props) {
  const { plan, step, numbers, yours, change, alone, ran } = props;
  const left = (line: [Part, ...Part[]]) => (alone ? isYours(line, alone.does) && "now" : ran && isYours(line, didIn(ran)) && "done") || undefined;
  if (step.parts.length === 0 && !step.note && !step.asks && !plan.pictures[step.key]) return null;
  return (
    <ol className="step-parts">
      {step.parts.length > 0 && step.commands.length > 0 && <ToCopy commands={step.commands} from={1} numbers={numbers} />}
      {linesOf(step).map((line, index) => (
        <LeftOut key={index} value={left(line)}>
          <Line line={line} {...props} />
        </LeftOut>
      ))}
      <YourShots plan={plan} step={step} change={yours ? change : undefined} />
      {step.note && <NoteAtStep {...props} />}
      {step.asks && (
        <li className="do">
          <PartDots kind="asks" />
          <p>
            <Words text={step.asks} />
          </p>
        </li>
      )}
    </ol>
  );
}

function Line({ line, ...props }: { line: Part[] } & Props) {
  const [{ what, text, menu, commands }] = line as [Part];
  const toRun = line.filter((part) => part.what === "run").flatMap((part) => part.commands);
  const to = line.filter((part) => part.what === "there");
  const places = to[0] && <Places from={keyAt(props.step, to[0])} count={to.length} numbers={props.numbers} />;
  const pictures = line.filter((part) => part.what === "picture").map((part) => <TakeButton key={keyAt(props.step, part)} number={keyAt(props.step, part)} numbers={props.numbers} />);
  const own = { commands, from: keyAt(props.step, line[0] as Part), numbers: props.numbers };
  if (what === "menu") {
    return (
      <Named kind="menu" name="In the menu">
        <MenuPath menu={menu} />
      </Named>
    );
  }
  if (what === "needs") {
    return (
      <Named kind="needs" name="Before you run it">
        <NeedLines parts={line} needs={props.needs} />
      </Named>
    );
  }
  if (what === "there") {
    return (
      <Named kind="there" name="Where to go">
        {places}
      </Named>
    );
  }
  if (what === "run") {
    return (
      <Named kind="run" name={toRun.length > 1 ? "Commands" : "Command"}>
        <RunCards commands={toRun} {...props} />
      </Named>
    );
  }
  if (what === "do") {
    const cards = toRun.length > 0 && <RunCards commands={toRun} {...props} />;
    if (!text) {
      return (
        <ToCopy {...own}>
          {cards}
          {pictures}
        </ToCopy>
      );
    }
    const kind = commands.length > 0 || cards ? "run" : places ? "there" : "do";
    return (
      <Item kind={kind} says>
        <p>
          <Words text={capital(text)} />
        </p>
        <Commands {...own} />
        {places}
        {cards}
        {pictures}
      </Item>
    );
  }
  if (what === "picture") {
    if (!text) {
      return (
        <Named kind="picture" name="Picture">
          {pictures}
        </Named>
      );
    }
    return (
      <li className="do">
        <PartDots kind="picture" />
        <p>
          <Words text={capital(text)} />
        </p>
        {pictures}
      </li>
    );
  }
  if (what === "commit" && commands.length > 0) return <CommitOn part={line[0] as Part} runs={props.runs} />;
  if (what === "message") {
    return (
      <Named kind="message" name="What to write">
        <Commands {...own} />
      </Named>
    );
  }
  if (what === "check" || what === "write" || what === "until" || what === "repeat") {
    return (
      <Named kind={what} name={{ check: "Check", write: "Write down", until: "Wait until it says yes", repeat: "Repeat" }[what]}>
        <Commands {...own} />
        <Should part={line[0] as Part} check={props.numbers.check(own.from)} />
      </Named>
    );
  }
  return (
    <Named kind={what} name={{ wait: "Wait", see: "You should see", files: "What goes in", commit: "Commit" }[what]}>
      {line.map((part, index) => (
        <p key={index}>
          <Words text={capital(part.text)} />
        </p>
      ))}
      {what === "wait" && <WaitNow wait={waitIn(props.step, line[0] as Part, props.live)} />}
    </Named>
  );
}

/** The branch to commit on, and whether the code is on it. */
function CommitOn({ part, runs }: { part: Part; runs: Runs | null }) {
  const branch = part.commands.join();
  return (
    <Named kind="commit" name={part.new ? "Commit on a new branch" : "Commit on this branch"}>
      <div className="commit-on">
        <b>{branch}</b>
        <CopyButton key={branch} text={branch} what="the branch's name" />
      </div>
      {runs?.branch === branch && (
        <p className="now-on">
          <StepDots kind="done" small /> The code is on it already.
        </p>
      )}
      {runs?.branch && runs.branch !== branch && (
        <p className="now-on">
          The code is on <b>{runs.branch}</b> now.
        </p>
      )}
    </Named>
  );
}

/** Commands that don't say what they're for. */
const ToCopy = ({ children, ...own }: { children?: ReactNode } & Parameters<typeof Commands>[0]) => (
  <Named kind="run" name={own.commands.length > 1 ? "Commands" : "Command"}>
    <Commands {...own} />
    {children}
  </Named>
);

const Named = ({ kind, name, children }: { kind: Part["what"]; name: string; children: ReactNode }) => (
  <Item kind={kind}>
    <h2>
      <span className="caps">{name}</span>
    </h2>
    {children}
  </Item>
);

/** One line of it. If it `says` what to do, that's in the place of a name. */
function Item({ kind, says = false, children }: { kind: Part["what"]; says?: boolean; children: ReactNode }) {
  const left = useContext(LeftOut);
  return (
    <li className={[says && "do", left === "now" && "is-yours"].filter(Boolean).join(" ") || undefined}>
      <PartDots kind={kind} />
      {children}
      {left && <small className="left-out">{left === "now" ? "Left out, so it's yours to do" : "The run left this to you"}</small>}
    </li>
  );
}
