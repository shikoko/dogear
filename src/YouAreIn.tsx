import type { AppRule } from "./api";
import { BigPicture } from "./BigPicture";
import { PeopleDots, PlanDots, SettingsDots } from "./dots";
import { personOf } from "./lib/people";
import { canTest, inList } from "./lib/plans";
import { Lights } from "./Lights";
import { Name } from "./Name";
import type { SharedProject } from "./peopleApi";
import type { Plan } from "./planApi";
import { Tile } from "./Tile";
import { useKeys } from "./useKeys";
import { Wall } from "./Wall";
import "./styles/pixel-button.css";
import "./styles/panels.css";
import "./styles/home.css";
import "./styles/plan-ends.css";
import "./styles/people.css";

interface Props {
  name: string;
  /** Undefined for the moment until it's known. */
  shared: SharedProject | undefined;
  /** The project's. */
  plans: Plan[];
  app: AppRule | undefined;
  /** To its Home, or to a plan. */
  onHome: () => void;
  onPlan: (plan: Plan) => void;
}

/** You've just joined a project. */
export function YouAreIn({ name, shared, plans, app, onHome, onPlan }: Props) {
  useKeys({ enter: onHome });
  const next = plans.find(canTest);
  const left = shared?.left ?? 0;
  const coming = left > 0 || !shared?.me;
  return (
    <main className="home plan-end joined">
      <BigPicture
        behind={<Wall shows="tick" draws dog />}
        title="You're in"
        words={`${name} is on this PC now. Everyone in it sees your answers and notes, and you see theirs.`}
      >
        <div className="actions">
          <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={onHome}>
            <span className="caps">See the test plans</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
        </div>
      </BigPicture>
      <div className="tiles">
        <Tile className="plan-tile" picture={<PlanDots />} name="First plan to test">
          {next ? (
            <>
              <h3 title={next.title}>{inList(next)}</h3>
              <Lights plan={next} on="" onStep={() => onPlan(next)} />
            </>
          ) : (
            <p>{coming ? `The plans and notes are still on their way.${left > 0 ? ` ${left} to go.` : ""}` : "There's nothing to test yet."}</p>
          )}
        </Tile>
        <Tile picture={<PeopleDots />} name="People">
          <div className="names">
            {shared?.members.filter((it) => it.person !== shared.me).map((it) => <Name key={it.person} person={personOf(shared, it.person)} />)}
          </div>
        </Tile>
        <Tile picture={<SettingsDots page="apps" />} name="Your app">
          <p>
            {app
              ? `Dogear records ${app.exe} while you're in it, for your notes.`
              : "Dogear records nothing of it yet. Add its app in the settings, with this project."}
          </p>
        </Tile>
      </div>
    </main>
  );
}
