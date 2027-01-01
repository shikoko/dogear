import { CopyDots, PlayDots, StepDots } from "./dots";
import { RunDots } from "./RunState";
import { type Numbers, SAID } from "./useNumbers";
import "./styles/open-note.css";
import "./styles/plan.css";
import "./styles/in-app.css";

interface Props {
  commands: string[];
  /** The number of the first one, in the small box. */
  from: number;
  numbers: Numbers;
}

/** Commands for the app's own console. A click runs one in the app if it can do that, and copies it if it can't. */
export function Commands({ commands, from, numbers }: Props) {
  if (commands.length === 0) return null;
  const problems = new Set(commands.map((_, index) => numbers.why(from + index)).filter(Boolean));
  return (
    <>
      <div className="commands">
        {commands.map((text, index) => (
          <Command key={index} text={text} number={from + index} numbers={numbers} />
        ))}
      </div>
      {[...problems].map((why) => (
        <p className="why-not" role="alert" key={why}>
          {why}
        </p>
      ))}
    </>
  );
}

/** You stay in the notebook, so that you can go on with the next. */
function Command({ text, number, numbers }: { text: string; number: number; numbers: Numbers }) {
  const [runs, went] = [numbers.runs(number), numbers.went(number)];
  // What it said is under it, and can be wrong.
  const isCompared = numbers.check(number)?.said !== undefined;
  const does = runs ? `Run ${text} in the app` : `Copy ${text}`;
  return (
    <button
      type="button"
      className={["command", runs && "runs", went && `is-${went}`].filter(Boolean).join(" ")}
      title={does}
      aria-label={went ? SAID[went](text) : does}
      aria-busy={went === "running"}
      onClick={() => numbers.press(number)}
    >
      {went === "running" || (went === "worked" && !isCompared) ? (
        <RunDots state={went} />
      ) : went === "copied" ? (
        <StepDots kind="done" />
      ) : runs ? (
        <PlayDots />
      ) : (
        <CopyDots small />
      )}
      <code>{text}</code>
      {went === "copied" && <span className="took">Copied</span>}
    </button>
  );
}
