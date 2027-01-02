import type { Running } from "./api";
import { BookDots, PartDots, PlayDots, StepDots } from "./dots";
import type { Does } from "./lib/testRun";
import { isOpen, partedIn } from "./lib/testRun";
import { keepsStory } from "./lib/story";
import type { Plan, Step } from "./planApi";
import { ToRunRow } from "./ToRunRow";

interface Props {
  plan: Plan;
  app: string;
  running: Running[];
  does: Does;
  /** The step you were on, from 1. 0 if you weren't on one. */
  at: number;
  /** You can start it. */
  yours: boolean;
}

/** Before a test run: that nothing has started, what Dogear will do, and what's left for you. */
export function BeforeRun({ plan, app, running, does, at, yours }: Props) {
  const { runs, whole, half, yours: hands } = partedIn(plan, does);
  const open = isOpen(plan.project, running);
  const isThere = running.some((it) => it.project === plan.project);
  return (
    <>
      <ol className="panel in-short">
        <li>
          <StepDots kind="skipped" small />
          <p>
            <b>Nothing has started.</b> {at > 0 ? `You're still at step ${at}, and your answers stay as they are.` : "This is only what Dogear will do."}
            {plan.run && " The films of the last run go away when you start."}
          </p>
        </li>
        <li>
          <PlayDots />
          <p>
            {runs.length === 0 ? (
              <>
                <b>There&apos;s nothing in it that Dogear can do by itself.</b> Every step needs your hands.
              </>
            ) : !open ? (
              <>
                <b>{isThere ? `${app} doesn't do anything for Dogear yet.` : `Open ${app} first.`}</b> Dogear does what&apos;s below in it, and films each step.
              </>
            ) : (
              <>
                <b>{yours ? "Start the run" : "Someone else is testing it,"}</b> {yours ? `and Dogear does what's below in ${app}, and films each step. Don't touch it meanwhile.` : "so you can't start it."}
              </>
            )}
          </p>
        </li>
        {runs.length > 0 && open && (
          <li>
            <BookDots small />
            <p>
              {keepsStory(plan.project, running) ? (
                <>
                  <b>Your story stays as it is.</b> Dogear gives <code>story keep</code> before the first step, and <code>story back</code> after the last.
                </>
              ) : (
                <>
                  <b>This version can&apos;t keep your story safe.</b> What the run changes stays changed.
                </>
              )}
            </p>
          </li>
        )}
        {runs.length > 0 && (
          <li>
            <PartDots kind="do" small />
            <p>
              <b>Then it&apos;s your turn:</b> you look at the films, and say what passed.
              {whole.length === 0 && " Every step needs your hands too, so it can be easier to do it all yourself."}
            </p>
          </li>
        )}
      </ol>
      <Group name="Dogear does all of it" steps={whole} {...{ plan, app, does }} />
      <Group name="Dogear does a part, and the rest is yours" steps={half} {...{ plan, app, does }} />
      <Group name="Only you can do it" steps={hands} {...{ plan, app, does }} />
    </>
  );
}

function Group({ name, steps, app, does }: { name: string; steps: Step[]; app: string; does: Does }) {
  if (steps.length === 0) return null;
  return (
    <section className="panel">
      <h2>
        {name} <em>{steps.length}</em>
      </h2>
      <ol className="to-run">
        {steps.map((step) => (
          <ToRunRow key={step.key} step={step} app={app} does={does} />
        ))}
      </ol>
    </section>
  );
}
