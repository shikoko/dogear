import { StepDots } from "./dots";
import type { Numbers } from "./useNumbers";
import "./styles/should.css";

/** What a command should say, and once it's run, what it said and whether that's right. It says nothing about the step itself. */
export function Should({ check }: { check: ReturnType<Numbers["check"]> }) {
  if (!check) return null;
  const { should, said, right } = check;
  const answer = (words: string) => <b>{words}</b>;
  if (said === undefined) return <p className="should">It should say {answer(should)}</p>;
  return (
    <p className={right ? "should is-right" : "should is-wrong"} role="status">
      <StepDots kind={right ? "done" : "wrong"} small />
      <span>
        {said ? <>It said {answer(said)}</> : "It said nothing"}
        {right ? ", as it should" : <>, and should say {answer(should)}</>}
      </span>
    </p>
  );
}
