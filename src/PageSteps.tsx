import type { Running } from "./api";
import { Commands } from "./Command";
import { CopyButton } from "./CopyButton";
import { PartDots } from "./dots";
import { numbersOf } from "./lib/numbers";
import { capital, keyAt, linesOf, titleOf } from "./lib/plans";
import { MenuPath } from "./MenuPath";
import { Places } from "./Places";
import type { Part, Section, Step } from "./planApi";
import { Should } from "./Should";
import { useNumbers } from "./useNumbers";
import { Words } from "./Words";
import "./styles/step-parts.css";
import "./styles/page-steps.css";

/** Nothing on a page is kept, so it's always as new. */
const NOTHING_YET = { has: () => false, add: () => {}, last: () => 0, did: () => {} };
/** Pictures are only for test plans. */
const NO_CAMERA = { shots: [], take: () => Promise.resolve(false) };

interface Props {
  project: string;
  /** The parts of "How it goes". */
  parts: Section[];
  running: Running[];
  /** What to paste to Claude to ask about a step. Without it there's nothing to copy. */
  forClaude?: (step: Step, number: number) => string;
}

/** How something goes, with the lines of a test plan's steps, and nothing to tick. */
export function PageSteps({ project, parts, running, forClaude }: Props) {
  const before = parts.map((_, at) => parts.slice(0, at).reduce((sum, part) => sum + part.steps.length, 0));
  return parts.map((part, at) => (
    <section className="part-of-page" key={at}>
      {part.name && <h3>{part.name}</h3>}
      {part.about && (
        <p>
          <Words text={part.about} />
        </p>
      )}
      <ol className="step-parts page-steps">
        {part.steps.map((step, index) => {
          const number = (before[at] ?? 0) + index + 1;
          return <PageStep key={step.key} number={number} project={project} step={step} running={running} text={forClaude?.(step, number)} />;
        })}
      </ol>
    </section>
  ));
}

interface StepProps {
  number: number;
  project: string;
  step: Step;
  running: Running[];
  /** What to paste to Claude to ask about it. */
  text: string | undefined;
}

function PageStep({ number, project, step: asked, running, text }: StepProps) {
  const step = { ...asked, parts: asked.parts.filter((part) => part.what !== "picture") };
  const numbers = useNumbers(project, numbersOf(project, step, null, running), NOTHING_YET, NO_CAMERA);
  const words = titleOf(step);
  const own = { numbers, from: 1 };
  const title = (
    <p>
      <Words text={words} />
    </p>
  );
  return (
    <li className="do">
      <b className="nth">{number}</b>
      {text ? (
        <div className="said">
          {title} <CopyButton text={text} what="this step for Claude" />
        </div>
      ) : (
        words && title
      )}
      {step.commands.length > 0 && <Commands commands={step.commands} {...own} />}
      {linesOf(step).map((line, index) => (
        <Line key={index} line={line} step={step} {...own} />
      ))}
      {step.asks && (
        <div className="line">
          <PartDots kind="asks" small />
          <p>
            <Words text={step.asks} />
          </p>
        </div>
      )}
    </li>
  );
}

function Line({ line, step, numbers }: { line: [Part, ...Part[]]; step: Step; numbers: ReturnType<typeof useNumbers> }) {
  const [first] = line;
  const places = line.filter((part) => part.what === "there");
  const [place] = places;
  const own = first.what === "there" || first.what === "run" ? [] : first.commands;
  const toRun = line.filter((part) => part.what === "run").flatMap((part) => part.commands);
  // The button says what it does by itself.
  const bare = first.what === "there";
  return (
    <div className={bare ? "line bare" : "line"}>
      {!bare && <PartDots kind={first.what} small />}
      {first.what === "menu" && <MenuPath menu={first.menu} />}
      {line
        .filter((part) => part.text && part.what !== "check")
        .map((part, index) => (
          <p key={index}>
            <Words text={capital(part.text)} />
          </p>
        ))}
      <Commands commands={own} from={keyAt(step, first)} numbers={numbers} />
      <Should part={first} check={numbers.check(keyAt(step, first))} />
      {place && <Places from={keyAt(step, place)} count={places.length} numbers={numbers} keys={false} />}
      {toRun.map((command) => (
        <p className="to-copy" key={command}>
          <code>{command}</code> <CopyButton text={command} what="the command" />
        </p>
      ))}
    </div>
  );
}
