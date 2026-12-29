import type { CSSProperties } from "react";
import { DogBeside } from "./Dog";
import { LOCK_LIGHTS, PLAN_LIGHTS, STEP_LIGHTS, WAIT_LIGHTS } from "./dots";
import "./styles/wall.css";

/** How many lights wide and tall each light of the small picture is here. */
const TIMES = 4;

const PICTURES = { plan: PLAN_LIGHTS, tick: STEP_LIGHTS.done, dash: STEP_LIGHTS.skipped, wait: WAIT_LIGHTS, lock: LOCK_LIGHTS };

interface Props {
  shows: keyof typeof PICTURES;
  /** The picture draws itself, and its light runs over the wall. */
  draws?: boolean;
  /** Dogear's dog lies beside a tick or a plan, if there's room. */
  dog?: boolean;
}

/** A wall of little lights, with one of Dogear's pictures lit on it. */
export function Wall({ shows, draws = false, dog = false }: Props) {
  const rows = PICTURES[shows];
  const lit = rows.flatMap((row, y) => [...row].flatMap((light, x) => (light === "#" ? [{ x, y }] : [])));
  const side = rows.length * TIMES;
  return (
    <div className={`wall shows-${shows}${draws ? " draws" : ""}${dog ? " has-dog" : ""}`} aria-hidden="true">
      <svg className="sign" viewBox={`0 0 ${side * 3} ${side * 3}`}>
        {lit.flatMap(({ x, y }) =>
          Array.from({ length: TIMES * TIMES }, (_, at) => {
            const [left, top] = [x * TIMES + (at % TIMES), y * TIMES + Math.floor(at / TIMES)];
            // A tick is drawn from the left to the right, and a plan a line at a time.
            const nth = shows === "plan" ? y * 9 + x : left;
            return <rect key={`${left},${top}`} className={shows === "plan" && y === 0 ? "next" : undefined} style={{ "--at": nth } as CSSProperties} x={left * 3 + 0.3} y={top * 3 + 0.3} width="2.4" height="2.4" rx="0.5" />;
          }),
        )}
      </svg>
      {dog && (shows === "tick" || shows === "plan") && <DogBeside shows={shows} draws={draws} />}
    </div>
  );
}
