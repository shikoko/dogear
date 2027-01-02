import { PartDots, PencilDots, RunningDots, StepDots, VideoDots } from "./dots";
import { titleOf } from "./lib/plans";
import { fileOf, isGoing, ranAt, speedIn, wrongIn } from "./lib/testRun";
import { LiveLine } from "./LiveLine";
import type { Step } from "./planApi";
import type { Live, TestRun } from "./testRunApi";
import { Words } from "./Words";

interface Props {
  step: Step;
  run: TestRun;
  /** What it still asks of you. */
  left: string[];
  /** What the run does right now. */
  live: Live | undefined;
  onOpen: () => void;
}

const CUT = { closed: "The app closed here", hung: "The app stopped answering here", stopped: "You stopped it here", quit: "Dogear was closed here" };

/** A step during the run, and after it: its film, and what didn't go right. */
export function RanTile({ step, run, left, live, onOpen }: Props) {
  const ran = ranAt(run, step);
  // While your story comes back there's nothing more to film.
  const over = !isGoing(run) || !!run.back;
  const isOn = !over && step.key === run.on;
  const cut = step.key === run.on ? run.cut : undefined;
  const wrong = ran ? wrongIn(ran) : [];
  const right = ran?.commands.filter((it) => it.right).length ?? 0;
  const written = ran?.commands.filter((it) => it.written && !it.refused) ?? [];
  const errors = ran?.wrong ?? 0;
  return (
    <button type="button" className="ran-step" disabled={!over && !ran} title="Open the step" onClick={onOpen}>
      <span className="its-film">
        {ran?.picture && <img src={fileOf(run, ran.picture)} alt="" decoding="async" />}
        {ran?.film && (
          <em>
            <VideoDots /> {Math.max(1, Math.round(ran.seconds))} s
          </em>
        )}
        {isOn && <RunningDots />}
        {!ran && !isOn && <small>{over ? "It didn't get here" : "Comes later"}</small>}
        {ran && !ran.film && <small>There&apos;s no film of it</small>}
      </span>
      <strong>
        <Words text={titleOf(step)} />
      </strong>
      {isOn && live?.step === step.key && <LiveLine live={live} />}
      {ran?.speed && <small>{speedIn(ran.speed)}</small>}
      {cut && (
        <small className="is-wrong">
          <StepDots kind="stop" small /> {CUT[cut]}
        </small>
      )}
      {written.map(({ command, said }, index) => (
        <small key={index}>
          <PencilDots />
          <span>
            <code>{command}</code>: {said || "nothing"}
          </span>
        </small>
      ))}
      {wrong.map(({ command, place, refused, said, should, times }, index) => (
        <small className="is-wrong" key={index}>
          <StepDots kind="wrong" small />
          {refused ? (
            <span>
              {place ? "It couldn't go there" : <code>{command}</code>}: {times ? `it worked ${times === 1 ? "once" : `${times} times`}, and then: ` : ""}
              {refused}
            </span>
          ) : (
            <span>{`It said ${said || "nothing"}, and should say ${should}`}</span>
          )}
        </small>
      ))}
      {(ran?.left ?? []).length > 0 && (
        <small>
          <StepDots kind="skipped" small />
          <span>
            Left out: <Words text={[...new Set(ran?.left)].map((command) => `\`${command}\``).join(", ")} />
          </span>
        </small>
      )}
      {errors > 0 && (
        <small className="is-wrong">
          <StepDots kind="wrong" small /> {errors === 1 ? "An error in the log" : `${errors} errors in the log`}
        </small>
      )}
      {left.length > 0 && (
        <small className="is-left">
          <PartDots kind="do" small />
          <span>
            Left for you: <Words text={left.join(". ")} />
          </span>
        </small>
      )}
      {right > 0 && (
        <small className="is-right">
          <StepDots kind="done" small /> {right === 1 ? "1 answer was right" : `${right} answers were right`}
        </small>
      )}
    </button>
  );
}
