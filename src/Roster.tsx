import { useState } from "react";
import { Label } from "./Chip";
import { PartDots } from "./dots";
import { everyone, type Known, lastHere, until } from "./lib/people";
import { Name } from "./Name";
import * as api from "./peopleApi";
import { useNameOf } from "./useNameOf";
import type { PeopleNow } from "./usePeople";
import "./styles/cloud.css";
import "./styles/people.css";

/** Everyone you test with, in any project, and what you're called yourself. */
export function Roster({ now, problem, ask }: Omit<PeopleNow, "invitation">) {
  const nameOf = useNameOf();
  const all = everyone(now);
  const invited = now.projects.flatMap(({ project, invited }) => invited.map((it) => ({ project, it })));
  const mine = now.projects.find((it) => it.mine) ?? now.projects[0];
  return (
    <div className="cards">
      <div className="choice cloud wide people roster">
        <span>Everyone you test with</span>
        {all.length + invited.length === 0 && <p>Nobody yet. You test your projects by yourself.</p>}
        <ul>
          {all.map((known) => (
            <One key={known.key} known={known} nameOf={nameOf} ask={ask} />
          ))}
          {invited.map(({ project, it }) => (
            <li key={`${project} ${it.id}`} className="waits">
              <span className="invited">
                <PartDots kind="wait" small /> Invited
              </span>
              <span className="chips">
                <Label words={nameOf(project)} />
              </span>
              <span>{until(it).replace(/^u/, "U")}</span>
              <button type="button" className="quiet" onClick={() => void ask(api.takeBack(project, it.id))}>
                Take it back
              </button>
            </li>
          ))}
        </ul>
        {problem && (
          <p className="wrong" role="alert">
            {problem}
          </p>
        )}
      </div>
      <You key={now.called} called={now.called} number={mine?.me || 1} ask={ask} />
      <div className="about-cloud">
        <p>To invite someone, open the project and choose People. Remove takes someone out of all your projects.</p>
      </div>
    </div>
  );
}

function One({ known, nameOf, ask }: { known: Known; nameOf: (project: string) => string; ask: PeopleNow["ask"] }) {
  const [asking, setAsking] = useState(false);
  const { person, projects } = known;
  const mine = projects.filter((it) => it.mine);
  async function remove() {
    for (const { project } of mine) if (!(await ask(api.removePerson(project, person.number)))) break;
    setAsking(false);
  }
  return (
    <li>
      <Name person={person} />
      <span className="chips">
        {projects.map(({ project }) => (
          <Label key={project} words={nameOf(project)} />
        ))}
      </span>
      <span>{asking ? "" : lastHere(known)}</span>
      {asking ? (
        <div className="sure">
          <button type="button" className="quiet" onClick={() => void remove()}>
            Remove {person.name}
          </button>
          <button type="button" className="quiet" onClick={() => setAsking(false)}>
            Keep
          </button>
        </div>
      ) : mine.length > 0 ? (
        <button type="button" className="quiet" onClick={() => setAsking(true)}>
          Remove
        </button>
      ) : (
        <i />
      )}
    </li>
  );
}

/** Your own name. It's kept when you press Enter or go on to something else. */
function You({ called, number, ask }: { called: string; number: number; ask: PeopleNow["ask"] }) {
  const [typed, setTyped] = useState(called);
  const name = typed.trim();
  const keep = () => void (name && name !== called && ask(api.callMe(name)));
  return (
    <form
      className="choice cloud"
      onSubmit={(event) => {
        event.preventDefault();
        keep();
      }}
    >
      <span>You</span>
      <p>This label is on your answers and notes, in all your projects.</p>
      <input
        aria-label="Your name"
        placeholder="Your name"
        autoComplete="off"
        maxLength={30}
        value={typed}
        onChange={(event) => setTyped(event.target.value)}
        onBlur={keep}
      />
      {name && <Name person={{ number, name }} />}
    </form>
  );
}
