import { useState } from "react";
import { StatusDots } from "./dots";
import { lastHere, sharerOf } from "./lib/people";
import { Name } from "./Name";
import type { People } from "./peopleApi";
import type { PhoneIn } from "./phonesApi";
import { PhoneCode } from "./PhoneCode";
import { PixelButton, StateLine } from "./PixelButton";
import { Switch } from "./Switch";
import type { PhonesNow } from "./usePhones";
import "./styles/cloud.css";
import "./styles/people.css";
import "./styles/phones.css";

/** A cloud copy that an iPhone can read. Your own has an empty address. */
interface Place {
  at: string;
  name: string;
}

/** Your own, and the ones of whoever shares a project with you. */
export function placesOf({ canShare, projects }: People): Place[] {
  const others = new Map(projects.filter((it) => !it.mine).map((it) => [it.at, `${sharerOf(it).name}'s projects`]));
  return [...(canShare ? [{ at: "", name: "Your projects" }] : []), ...[...others].map(([at, name]) => ({ at, name }))];
}

interface Props extends PhonesNow {
  places: Place[];
  at: string | null;
  onPlace: (at: string) => void;
  /** To the page that sets up the cloud copy. */
  onSetUp: () => void;
}

/** Dogear on an iPhone: the code that lets one in, and the ones that are in. */
export function Phones({ places, at, onPlace, onSetUp, now, code, problem, show, hide, remove }: Props) {
  const wrong = problem && (
    <p className="wrong" role="alert">
      {problem}
    </p>
  );
  if (at === null) {
    return (
      <div className="cards">
        <div className="choice cloud wide">
          <span>Your notes on your iPhone</span>
          <StateLine>Not set up</StateLine>
          <p>Your iPhone reads your cloud copy, so that comes first. It&apos;s in your own Cloudflare account, and free.</p>
          <PixelButton accent onClick={onSetUp}>
            Set up the cloud copy
          </PixelButton>
        </div>
      </div>
    );
  }
  const isMine = at === "";
  const phones = now?.phones ?? [];
  return (
    <div className="cards">
      <div className="choice cloud wide let-in">
        <span>Let an iPhone in</span>
        {places.length > 1 && <Switch label="What the iPhone shows" choices={places.map((it) => ({ is: it.at, name: it.name }))} chosen={at} onChoose={onPlace} />}
        {code ? (
          <PhoneCode code={code} scanned={now?.waits?.scanned ?? false} onHide={() => void hide()} />
        ) : (
          <>
            <p>
              {isMine
                ? "Your notes, test plans, wiki and test cases on your iPhone, also while this PC is off. They come from your cloud copy."
                : "The projects that are shared with you, on your iPhone, also while this PC is off."}
            </p>
            {wrong}
            <PixelButton accent onClick={() => void show()}>
              Show the code
            </PixelButton>
          </>
        )}
        {code && wrong}
      </div>
      <div className="choice cloud">
        <span>Who gets in</span>
        <p>
          <b>Only an iPhone that scanned a code.</b> Anyone else who finds the address sees no notes, no names and no pictures.
        </p>
        {isMine && (
          <p>
            <b>People you invite</b> add theirs in their own Dogear. It only sees the projects you share with them.
          </p>
        )}
      </div>
      {phones.length > 0 && (
        <div className="choice cloud wide people phones">
          <span>{phones.length === 1 ? "1 iPhone is in" : `${phones.length} iPhones are in`}</span>
          <ul>
            {phones.map((phone) => (
              <One
                key={phone.number}
                phone={phone}
                isOnly={phones.filter((it) => it.person.number === phone.person.number).length === 1}
                onRemove={() => remove(phone.number)}
              />
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

interface OneProps {
  phone: PhoneIn;
  /** Whoever has it has no other one in. */
  isOnly: boolean;
  onRemove: () => Promise<unknown>;
}

function One({ phone, isOnly, onRemove }: OneProps) {
  const [asking, setAsking] = useState(false);
  const { person, made, last, locks, sees } = phone;
  return (
    <li>
      <Name person={person} you={!person.name} />
      <span>{asking ? "" : lastHere({ last })}</span>
      {!asking && (
        <button type="button" className="quiet" onClick={() => setAsking(true)}>
          Remove
        </button>
      )}
      {asking ? (
        <div className="sure">
          <span>It&apos;s locked out right away, also if it&apos;s lost.</span>
          <button type="button" className="quiet" onClick={() => void onRemove().then(() => setAsking(false))}>
            Remove it
          </button>
          <button type="button" className="quiet" onClick={() => setAsking(false)}>
            Keep
          </button>
        </div>
      ) : (
        <small>
          {locks && <StatusDots status="fixed" small />}
          <span>
            {locks ? "Opens with Face ID." : "Opens without Face ID."} {seesWhat(sees)}
            {!isOnly && ` It's in since ${new Date(made).toLocaleDateString([], { day: "numeric", month: "long" })}.`}
          </span>
        </small>
      )}
    </li>
  );
}

function seesWhat(sees: string[] | null): string {
  if (!sees) return "Sees all your projects.";
  return sees.length === 0 ? "Sees no project." : `Sees only ${sees.join(", ").replace(/, ([^,]*)$/, " and $1")}.`;
}
