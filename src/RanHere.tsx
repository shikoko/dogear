import type { Ref } from "react";
import { PartDots, StepDots } from "./dots";
import { leftAt, wrongIn } from "./lib/testRun";
import type { Step } from "./planApi";
import type { RanStep, TestRun } from "./testRunApi";
import { Words } from "./Words";
import "./styles/alone.css";

interface Props {
  step: Step;
  run: TestRun;
  ran: RanStep;
  app: string;
  /** You can answer it. */
  yours: boolean;
  /** In the small box, which has no film. */
  inBox?: boolean;
  ref?: Ref<HTMLElement>;
}

/** Over the lines of a step once Dogear has done them: that it's over, what it did, and what's left for you. It's there until
 *  you've said how the step went. */
export function RanHere({ step, run, ran, app, yours, inBox = false, ref }: Props) {
  const cut = run.on === step.key ? run.cut : undefined;
  const left = leftAt(step, ran);
  const isOdd = wrongIn(ran).length + ran.wrong > 0;
  const why = cut && { closed: `${app} closed.`, hung: `${app} stopped answering.`, stopped: "You stopped it.", quit: "Dogear was closed." }[cut];
  const look = ran.film && !inBox ? "look at the film, and " : "";
  return (
    <section className={cut ? "alone is-cut" : "alone is-over"} role="status" ref={ref}>
      <h2>
        <StepDots kind={cut ? "stop" : "done"} /> <span className="caps">{cut ? "Dogear didn't finish this step" : "Dogear is done with this step"}</span>
      </h2>
      <p>{[why, didWords(ran, !!cut)].filter(Boolean).join(" ")}</p>
      {isOdd && <p className="went-wrong">Something went wrong. It&apos;s in red below.</p>}
      {left.length > 0 && (
        <>
          <h3>Left for you</h3>
          <ul>
            {left.map((words, index) => (
              <li key={index}>
                <PartDots kind="do" small />
                <p>
                  <Words text={words} />
                </p>
              </li>
            ))}
          </ul>
        </>
      )}
      {yours && (
        <p>
          {left.length > 0 ? "Once you've done that, " : "Now "}
          {look}
          {step.asks ? "answer the question with Yes or No." : "say Done or Wrong."} {inBox && ran.film ? "The film is in the notebook." : "Dogear never does that for you."}
        </p>
      )}
    </section>
  );
}

const count = (many: number, one: string) => (many === 1 ? `1 ${one}` : `${many} ${one}s`);

/** "It went there, ran 2 commands and filmed it." */
function didWords({ commands, film }: RanStep, isCut: boolean): string {
  const places = commands.filter((it) => it.place && !it.refused).length;
  const gave = commands.filter((it) => !it.place && !it.refused).length;
  const all = [places === 1 && "went there", places > 1 && `went to ${places} places`, gave > 0 && `ran ${count(gave, "command")}`, film && "filmed it"].filter(Boolean);
  if (all.length === 0) return "";
  const words = [all.slice(0, -1).join(", "), all.at(-1)].filter(Boolean).join(" and ");
  return `${isCut ? "Before that, it" : "It"} ${words}.`;
}
