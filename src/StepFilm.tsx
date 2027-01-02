import { useState } from "react";
import { FilmDots } from "./dots";
import { countOf } from "./lib/runs";
import { fileOf, speedIn } from "./lib/testRun";
import { PlaySign } from "./PlaySign";
import type { Plan } from "./planApi";
import { Lines } from "./Printed";
import type { Line } from "./runApi";
import { printedInRun, type RanStep, type TestRun } from "./testRunApi";
import { NotRun } from "./ToRunRow";
import { useNameOf } from "./useNameOf";
import "./styles/step-film.css";

interface Props {
  plan: Plan;
  run: TestRun;
  ran: RanStep;
  change: (asked: Promise<void>) => Promise<boolean>;
  /** To all the films of the run. */
  onAll: () => void;
}

/** What a test run filmed at a step, and what the app wrote in its log. What came of its commands is at the commands. It says
 *  nothing about whether the step is fine. */
export function StepFilm({ plan, run, ran, change, onAll }: Props) {
  const [playing, setPlaying] = useState(false);
  const [whole, setWhole] = useState<Line[] | null>(null);
  const app = useNameOf()(plan.project);
  const shown = whole ?? ran.errors;
  return (
    <section className="step-film">
      <h2>
        <FilmDots /> <span className="caps">Filmed in the run{ran.version && `, in ${ran.version}`}</span>
        <button type="button" className="quiet" onClick={onAll}>
          <span className="caps">All of the run</span>
        </button>
      </h2>
      {ran.film && (
        <div className="shot">
          {playing || !ran.picture ? <video src={fileOf(run, ran.film)} autoPlay={playing} controls loop /> : <img src={fileOf(run, ran.picture)} alt="How the step ended in the run" />}
          {!playing && ran.picture && <PlaySign label="Play the film" onPlay={() => setPlaying(true)} />}
        </div>
      )}
      {!ran.film && <p className="in-log">{ran.unfilmed || "There's no film of it."}</p>}
      {ran.speed && <p className="in-log">{speedIn(ran.speed)}</p>}
      {ran.left && ran.left.length > 0 && (
        <p className="in-log">
          <NotRun app={app} commands={[...new Set(ran.left)]} />
        </p>
      )}
      {shown.length > 0 && <Lines lines={shown} kind="numbered" target={ran.errors[0]?.number} />}
      {ran.lines > 0 && (
        <p className="in-log">
          {countOf(ran.lines)} in the log
          {(whole || ran.lines > shown.length) && (
            <button type="button" className="quiet" onClick={() => (whole ? setWhole(null) : void change(printedInRun(plan, ran.step).then(setWhole)))}>
              <span className="caps">{whole ? "Show less" : "Show all"}</span>
            </button>
          )}
        </p>
      )}
    </section>
  );
}
