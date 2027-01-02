import { useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { Listed } from "../api";
import { Crumb } from "../Crumb";
import { StepDots } from "../dots";
import { FirstThere } from "../FirstThere";
import { Lights } from "../Lights";
import { MenuPath } from "../MenuPath";
import { keyOf, when } from "../lib/notes";
import { capital, checkedAt, introOf, isWaiting, kindOf, left, nameOf, saidAt, stepsOf, whyWrong, wordsOf } from "../lib/plans";
import type { Round } from "../lib/rounds";
import { lasted } from "../lib/runs";
import { onceEach, startOf } from "../lib/shared";
import { isNeeded, treeOf } from "../lib/ways";
import { Name } from "../Name";
import type { Part, Plan, Step } from "../planApi";
import { PlansPage } from "../PlansPage";
import { SaidBy } from "../SaidBy";
import { Twigs } from "../Ways";
import { useWho } from "../useWho";
import { Words } from "../Words";
import "../styles/list-page.css";
import "../styles/steps-page.css";
import "./styles/reading.css";

interface ListProps {
  plans: Plan[];
  onPlan: (plan: Plan) => void;
  onRound: (round: Round) => void;
}

/** The test plans as on the PC. Here they're only there to read. */
export const PlansOnPhone = (props: ListProps) => <PlansPage {...props} mixed={false} />;

interface Props {
  plan: Plan;
  notes: Listed[];
  onNote: (note: Listed) => void;
}

/** A plan to read: every step, and how it went. */
export function PlanOnPhone({ plan, notes, onNote }: Props) {
  const [open, setOpen] = useState(plan.on);
  const steps = stepsOf(plan);
  const row = (step: Step) => {
    const isOpen = step.key === open;
    const kind = kindOf(plan, step);
    const says = (
      <>
        <StepDots kind={kind} />
        <span>
          <Words text={wordsOf(step)} />
        </span>
      </>
    );
    // Whether it has to be done depends on an answer that isn't there yet.
    if (!isNeeded(plan, step)) {
      return (
        <div className={`step is-${kind}`} key={step.key}>
          {says}
        </div>
      );
    }
    return (
      <div className="row" key={step.key}>
        <button type="button" className={`step is-${kind}`} aria-expanded={isOpen} onClick={() => setOpen(isOpen ? "" : step.key)}>
          {says}
        </button>
        {isOpen && <Inside plan={plan} step={startOf(plan, step)} notes={notes} onNote={onNote} />}
      </div>
    );
  };
  return (
    <>
      <Crumb>
        <small>
          {steps.length - left(plan)} of {steps.length}
        </small>
      </Crumb>
      <main className="list-page steps-page">
        <h1>{nameOf(plan).replaceAll("`", "")}</h1>
        <p className="facts">
          {plan.branch && <code>{plan.branch}</code>}
          <small>{[plan.version, when(plan.at)].filter(Boolean).join(", ")}</small>
        </p>
        {plan.unreadable && <p role="alert">{plan.unreadable}</p>}
        {isWaiting(plan) && (
          <p className="kept">
            Not ready yet: <Words text={plan.notReady} />
          </p>
        )}
        {plan.held && !plan.held.mine && left(plan) > 0 && (
          <p className="kept">
            <Name person={plan.held} locks /> is on it.
          </p>
        )}
        {introOf(plan) && (
          <p className="intro">
            <Words text={introOf(plan)} />
          </p>
        )}
        <Lights plan={plan} on={plan.on} onStep={() => {}} />
        {plan.sections.map(
          (section, index) =>
            section.steps.length > 0 && (
              <section key={index}>
                {section.name && <h2>{section.name}</h2>}
                <div className="rows">
                  <Twigs plan={plan} twigs={treeOf(onceEach(section.steps))} row={row} />
                </div>
              </section>
            ),
        )}
      </main>
    </>
  );
}

/** What a part of a step is, where its words don't say it. */
const SAYS: Partial<Record<Part["what"], string>> = {
  run: "Command",
  needs: "Before that",
  there: "Where to go",
  wait: "Wait",
  see: "You should see",
  check: "It should say",
  write: "Write down",
  until: "Wait until it says yes",
  repeat: "Repeat",
  commit: "Branch",
  files: "Files",
  message: "Message",
};

/** What a step says, and what you said about it. Its buttons are on the PC, where the app is. */
function Inside({ plan, step, notes, onNote }: Props & { step: Step }) {
  const isShared = !!useWho()(plan.project);
  const answer = plan.answers[step.key];
  const checks = checkedAt(plan, step, notes);
  const its = [...new Set([...(checks ? [checks] : []), ...whyWrong(plan, step, notes)])];
  const pictures = plan.pictures[step.key] ?? [];
  const parts = step.parts.flatMap((part) => {
    const says = inWords(part);
    return says ? [{ name: SAYS[part.what], says }] : [];
  });
  const isEmpty = !step.title && parts.length === 0 && !step.asks && !answer?.text && its.length === 0 && pictures.length === 0 && !isShared;
  if (isEmpty) return null;
  return (
    <div className="inside">
      {step.title && parts.length === 0 && (
        <p>
          <Words text={step.text} />
        </p>
      )}
      {parts.map(({ name, says }, at) => (
        <section key={at}>
          {name && <h3>{name}</h3>}
          {says}
        </section>
      ))}
      {step.asks && (
        <section>
          <h3>Question</h3>
          <p>
            <Words text={step.asks} />
          </p>
        </section>
      )}
      {!isShared && answer?.text && (
        <section>
          <h3>{saidAt(plan, step) === "wrong" ? "What you said was wrong" : "What you said"}</h3>
          <p>{answer.text}</p>
        </section>
      )}
      <SaidBy plan={plan} step={step} />
      {its.map((it) => (
        <button type="button" className="chip" key={keyOf(it)} onClick={() => onNote(it)}>
          <span>{it.note.text}</span>
        </button>
      ))}
      {pictures.map((it) => (
        <FirstThere key={it.name} from={[convertFileSrc(it.small || it.file)]} alt={it.words || "The picture you took at this step"} loading="lazy" />
      ))}
    </div>
  );
}

/** Nothing for what only says where a button goes. */
function inWords({ what, text, menu, commands, seconds, times }: Part) {
  if (what === "menu") return <MenuPath menu={menu} />;
  if (what === "run") return <code>{commands[0]}</code>;
  if (text) {
    return (
      <p>
        <Words text={capital(text)} />
      </p>
    );
  }
  const [command] = commands;
  if (what === "until" || what === "repeat") {
    return (
      <p>
        <code>{command}</code>, {what === "until" ? `${lasted(seconds ?? 0)} at most` : `${times} times`}
      </p>
    );
  }
  return command && what !== "there" && what !== "picture" && what !== "check" ? <code>{command}</code> : null;
}
