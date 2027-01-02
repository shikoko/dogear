import type { Listed, Running } from "./api";
import { BigPicture, hasPicture, NotePicture } from "./BigPicture";
import { BookDots, FilmDots, PlanDots, StatusDots, StepDots } from "./dots";
import { InLights } from "./InLights";
import { lentTo } from "./lib/lent";
import { checkedAt, introOf, isAgain, stateOf, stepsOf } from "./lib/plans";
import { forEachNote } from "./lib/shared";
import { runningFor } from "./lib/version";
import { neededIn } from "./lib/ways";
import { PageChip } from "./PageChip";
import type { Plan } from "./planApi";
import { Thumbnail } from "./Thumbnail";
import { Tile } from "./Tile";
import { useWiki } from "./useWiki";
import { Wall } from "./Wall";
import { WhoTests } from "./WhoTests";
import { Words } from "./Words";
import "./styles/pixel-button.css";
import "./styles/panels.css";
import "./styles/home.css";
import "./styles/plan-ends.css";

interface Props {
  plan: Plan;
  /** The project's other plans. */
  others: Plan[];
  notes: Listed[];
  /** The versions of the apps that are running. */
  running: Running[];
  onStart: () => void;
  /** To the films of its test run. */
  onRunPage?: (() => void) | undefined;
  /** Says who tests it. */
  onTesters: (testers: string) => void;
}

/** What a plan is about and what's in it, before its first step. Its title is over it, in the bar. */
export function PlanIntro({ plan, others, notes, running, onStart, onRunPage, onTesters }: Props) {
  const open = stepsOf(plan).filter((step) => stateOf(plan, step) === "open");
  const count = (kind: "ask" | "stop") => open.filter((step) => step.kind === kind).length;
  const checks = open
    .flatMap((step) => forEachNote(plan, step))
    .filter((step) => !plan.answers[step.key])
    .flatMap((step) => checkedAt(plan, step, notes) ?? []);
  const again = open.filter((step) => isAgain(plan, step)).length;
  const about = introOf(plan);
  const shown = checks.find(hasPicture);
  const lent = shown ? undefined : lentTo(plan, others, notes);
  const waits = <Wall shows="plan" draws dog />;
  const hasPage = useWiki().pages.some((it) => it.project === plan.project && it.name === plan.page);
  const yours = runningFor(plan.project, plan.version, running);
  const sections = plan.sections
    .map((section) => ({ name: section.name, steps: neededIn(plan, section).filter((step) => open.includes(step)) }))
    .filter(({ steps }) => steps.length > 0);
  return (
    <main className="home plan-end">
      <BigPicture
        behind={shown ? <NotePicture listed={shown} /> : lent ? <InLights key={lent.id} listed={lent} instead={waits} /> : waits}
        count={open.length}
        what={open.length === 1 ? "step" : "steps"}
        words={about && <Words text={about} />}
      >
        {yours.other && (
          <p className="update-first">
            This plan is for {plan.version}, and you&apos;re running {yours.versions}.
          </p>
        )}
        <div className="actions">
          <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={onStart}>
            <span className="caps">Start</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
          {plan.shared && !plan.each && <span>Starting it locks it for the others.</span>}
        </div>
      </BigPicture>
      <div className="tiles">
        <Tile picture={<PlanDots />} name="In this plan">
          <ul className="parts">
            {sections.map(({ name, steps }, index) => (
              <li key={index}>
                <span>{name || "Steps"}</span> <b>{steps.length}</b>
              </li>
            ))}
          </ul>
        </Tile>
        <WhoTests plan={plan} onChoose={onTesters} />
        {hasPage && (
          <Tile picture={<BookDots />} name="In the wiki">
            <PageChip project={plan.project} name={plan.page} />
          </Tile>
        )}
        {plan.run && (
          <Tile picture={<FilmDots />} name="Filmed in the run" count={plan.run.steps.length}>
            <button type="button" className="quiet" onClick={onRunPage}>
              <span className="caps">See the films</span>
            </button>
          </Tile>
        )}
        {again > 0 && <Tile picture={<StepDots kind="again" />} name="Test again" colour="is-again" count={again} />}
        {checks.length > 0 && (
          <Tile picture={<StatusDots status="check" />} name="Your notes" colour="status-check" count={checks.length}>
            <div className="thumbs-of">
              {checks.slice(0, 3).map((it) => (
                <Thumbnail key={it.id} listed={it} />
              ))}
            </div>
          </Tile>
        )}
        {count("ask") > 0 && (
          <Tile picture={<StepDots kind="ask" />} name={count("ask") === 1 ? "Question" : "Questions"} colour="is-ask" count={count("ask")}>
            <p>Claude wants to know what you think.</p>
          </Tile>
        )}
        {count("stop") > 0 && (
          <Tile picture={<StepDots kind="stop" />} name={count("stop") === 1 ? "Stop" : "Stops"} colour="is-stop" count={count("stop")}>
            <p>Claude wants to hear from you before you go on.</p>
          </Tile>
        )}
      </div>
    </main>
  );
}
