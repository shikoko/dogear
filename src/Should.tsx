import { PencilDots, StepDots } from "./dots";
import { lasted } from "./lib/runs";
import type { Part } from "./planApi";
import type { Numbers } from "./useNumbers";
import "./styles/should.css";

const answer = (words: string) => <b>{words}</b>;
const itSaid = (said: string) => (said ? <>It said {answer(said)}</> : "It said nothing");

/** What's under the command of a line that waits for an answer, or that's done several times: what to expect, and once it's
 *  run, what the app said. It says nothing about the step itself. */
export function Should({ part, check }: { part: Part; check: ReturnType<Numbers["check"]> }) {
  if (part.what === "repeat") return <p className="should">{part.times} times</p>;
  // Another line can have the same number, if it has no command of its own.
  if (!check || !["check", "write", "until"].includes(part.what)) return null;
  const { should, said, right, waited } = check;
  if (said === undefined) {
    return (
      <p className="should">
        {part.what === "write" ? "Dogear writes down what it says" : part.what === "until" ? `It can take ${lasted(part.seconds ?? 0)}` : <>It should say {answer(should)}</>}
      </p>
    );
  }
  if (part.what === "write") {
    return (
      <p className="should" role="status">
        <PencilDots />
        <span>{itSaid(said)}</span>
      </p>
    );
  }
  if (part.what === "until") {
    return (
      <p className={right ? "should is-right" : "should"} role="status">
        <StepDots kind={right ? "done" : "skipped"} small />
        <span>
          {itSaid(said)}
          {!right ? ", so not yet" : waited ? `, after ${lasted(waited)}` : ""}
        </span>
      </p>
    );
  }
  return (
    <p className={right ? "should is-right" : "should is-wrong"} role="status">
      <StepDots kind={right ? "done" : "wrong"} small />
      <span>
        {itSaid(said)}
        {right ? ", as it should" : <>, and should say {answer(should)}</>}
      </span>
    </p>
  );
}
