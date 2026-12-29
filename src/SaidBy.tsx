import { By } from "./By";
import { StepDots } from "./dots";
import { when } from "./lib/notes";
import { SAID } from "./lib/plans";
import type { Answer, Plan, Step } from "./planApi";
import { useWho } from "./useWho";

interface Props {
  plan: Plan;
  /** If it checks several notes, it's the one for the note you're at. */
  step: Step;
  /** What was typed shows somewhere else already. */
  short?: boolean;
}

/** Who answered a step of a shared project, when and in which version, and under it what somebody else said before that. */
export function SaidBy({ plan: { project, answers }, step, short = false }: Props) {
  const who = useWho();
  const now = answers[step.key];
  if (!now || !who(project, now.by)) return null;
  const others = (now.before ?? []).filter((it) => who(project, it.by)?.person.number !== who(project, now.by)?.person.number);
  return (
    <div className="said-by">
      <One project={project} said={now} short={short} />
      {others.reverse().map((it, at) => <One key={at} project={project} said={it} />)}
    </div>
  );
}

function One({ project, said, short = false }: { project: string; said: Answer; short?: boolean }) {
  const { verdict, by, at, version, text } = said;
  const then = [at && when(at), version && `in ${version}`].filter(Boolean).join(", ");
  return (
    <>
      <div className={`is-${verdict}`}>
        <StepDots kind={verdict} /> <b>{SAID[verdict]}</b> <By project={project} by={by} /> {then && <span>{then}</span>}
      </div>
      {text && !short && <p>{text}</p>}
    </>
  );
}
