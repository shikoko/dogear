import { useState } from "react";
import { PartDots, StatusDots, WarningDots } from "./dots";
import { lastHere, onTheirPc, personOf, until } from "./lib/people";
import { Name } from "./Name";
import * as api from "./peopleApi";
import type { PeopleNow } from "./usePeople";

interface Props {
  shared: api.SharedProject;
  problem: string;
  ask: PeopleNow["ask"];
}

/** Everyone in a project, with what their PC has of it, and the invitations that nobody has used yet. */
export function Members({ shared, problem, ask }: Props) {
  const { project, mine, me, members, invited } = shared;
  const count = members.length + invited.length;
  return (
    <div className={mine ? "choice cloud wide people" : "choice cloud wide people not-mine"}>
      <span>{count === 1 ? "1 person" : `${count} people`}</span>
      <How shared={shared} problem={problem} />
      <ul>
        {members.map((member) => (
          <One key={member.person} shared={shared} member={member} isMe={member.person === me} ask={ask} />
        ))}
        {invited.map((it) => (
          <li key={`invited ${it.id}`} className="waits">
            <b>Someone new</b>
            <span>Invited, {until(it)}</span>
            <i />
            <button type="button" className="quiet" onClick={() => void ask(api.takeBack(project, it.id))}>
              Take it back
            </button>
            <small>
              <PartDots kind="wait" small /> <span>Waiting for them to open the link</span>
            </small>
          </li>
        ))}
      </ul>
    </div>
  );
}

function One({ shared, member, isMe, ask }: { shared: api.SharedProject; member: api.Member; isMe: boolean; ask: Props["ask"] }) {
  const [asking, setAsking] = useState(false);
  const { project, mine } = shared;
  const { person, git, pc } = member;
  const { name } = personOf(shared, person);
  const { words, isBehind } = onTheirPc(pc);
  return (
    <li>
      <Name person={personOf(shared, person)} />
      <span>{isMe ? "You, on this PC" : lastHere(member)}</span>
      {mine ? (
        <label title={`${name} makes the commits, tags and pushes`}>
          <input type="checkbox" checked={git} onChange={(event) => void ask(api.doesGit(project, person, event.target.checked))} />
          Does git
        </label>
      ) : (
        <em>{git && "Does git"}</em>
      )}
      {mine && !isMe && !asking ? (
        <button type="button" className="quiet" onClick={() => setAsking(true)}>
          Remove
        </button>
      ) : (
        <i />
      )}
      {asking ? (
        <div className="sure">
          <span>Take {name} out of this project?</span>
          <button type="button" className="quiet" onClick={() => void ask(api.removePerson(project, person)).then(() => setAsking(false))}>
            Remove {name}
          </button>
          <button type="button" className="quiet" onClick={() => setAsking(false)}>
            Keep
          </button>
        </div>
      ) : (
        words && (
          <small className={isBehind ? "behind" : undefined}>
            {isBehind ? <WarningDots /> : <StatusDots status="fixed" small />} <span>{words}</span>
          </small>
        )
      )}
    </li>
  );
}

const notes = (count: number, one: string, more: string) => (count === 1 ? `1 note ${one}` : `${count} notes ${more}`);

/** What's in the way, or on its way. */
function How({ shared: { offline, left, waiting, problem: went }, problem }: { shared: api.SharedProject; problem: string }) {
  const wrong = problem || went;
  if (wrong) {
    return (
      <p className="wrong" role="alert">
        {wrong}
      </p>
    );
  }
  if (offline) return <p>The cloud copy can&apos;t be reached right now. Dogear tries again every minute.</p>;
  if (left > 0) return <p>{notes(left, "is", "are")} still on the way.</p>;
  if (waiting > 0) return <p>{notes(waiting, "is", "are")} waiting for room. Marking notes as fixed makes room.</p>;
  return null;
}
