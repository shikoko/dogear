import { CopyDots, PlayDots, StepDots } from "./dots";
import { RunDots } from "./RunState";
import { useKeys } from "./useKeys";
import { type AskingAt, type Numbers, SAID } from "./useNumbers";
import { Words } from "./Words";
import "./styles/open-note.css";
import "./styles/plan.css";
import "./styles/in-app.css";
import "./styles/pixel-button.css";

interface Props {
  commands: string[];
  /** The number of the first one, in the small box. */
  from: number;
  numbers: Numbers;
}

/** Commands for the app's own console. A click runs one in the app if it can do that, and copies it if it can't. */
export function Commands({ commands, from, numbers }: Props) {
  if (commands.length === 0) return null;
  const { asking } = numbers;
  const problems = new Set(commands.map((_, index) => numbers.why(from + index)).filter(Boolean));
  return (
    <>
      <div className="commands">
        {commands.map((text, index) => (
          <Command key={index} text={text} number={from + index} numbers={numbers} />
        ))}
      </div>
      {asking && asking.key >= from && asking.key < from + commands.length && <AskFirst {...asking} />}
      {[...problems].map((why) => (
        <p className="why-not" role="alert" key={why}>
          {why}
        </p>
      ))}
    </>
  );
}

/** Under the command that you pressed. Nothing goes to the app before you say yes. */
function AskFirst({ words, answer }: AskingAt) {
  const no = () => answer(false);
  useKeys({ y: () => answer(true), n: no, escape: no }, true);
  return (
    <div className="ask-first" role="alert">
      <p>
        <Words text={words} />
      </p>
      <div className="actions">
        <button type="button" className="pixel accent" aria-keyshortcuts="Y" onClick={(event) => event.detail < 2 && answer(true)}>
          <span className="caps">Yes</span> <kbd aria-hidden="true">Y</kbd>
        </button>
        <button type="button" className="pixel" aria-keyshortcuts="N" onClick={no}>
          <span className="caps">No</span> <kbd aria-hidden="true">N</kbd>
        </button>
      </div>
    </div>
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
