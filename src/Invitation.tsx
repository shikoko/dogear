import { type FormEvent, useEffect, useState } from "react";
import * as app from "./api";
import { BigPicture } from "./BigPicture";
import { PartDots, PlanDots, SettingsDots } from "./dots";
import { appOf, labelled, windowsOf } from "./lib/joining";
import { Name } from "./Name";
import * as api from "./peopleApi";
import { PixelButton } from "./PixelButton";
import { Tile } from "./Tile";
import { useNameOf } from "./useNameOf";
import type { PeopleNow } from "./usePeople";
import { Wall } from "./Wall";
import "./styles/panels.css";
import "./styles/home.css";
import "./styles/plan-ends.css";
import "./styles/people.css";

interface Props {
  invitation: api.Invitation;
  called: string;
  /** The apps on your list. */
  apps: app.AppRule[];
  problem: string;
  ask: PeopleNow["ask"];
  /** You're in the project, whose folder this is. `fresh` if you just joined. */
  onIn: (project: string, fresh: boolean) => void;
}

/** What you see in Dogear once you've opened an invitation: what it's for, and what leaves this PC if you join. */
export function Invitation({ invitation, called, apps, problem, ask, onIn }: Props) {
  const { about, here } = invitation;
  const notNow = () => void ask(api.notNow());
  if (!about) {
    return (
      <main className="home plan-end">
        <BigPicture
          behind={<Wall shows={invitation.problem ? "dash" : "wait"} />}
          title={invitation.problem ? "You can't join with this" : "Looking at the invitation"}
          words={invitation.problem}
        >
          {invitation.problem && (
            <div className="actions">
              <PixelButton accent onClick={notNow}>
                OK
              </PixelButton>
            </div>
          )}
        </BigPicture>
      </main>
    );
  }
  if (here) {
    return (
      <main className="home plan-end">
        <BigPicture behind={<Wall shows="tick" dog />} title={`You're in ${about.name} already`}>
          <div className="actions">
            <PixelButton
              accent
              onClick={() => {
                notNow();
                onIn(here, false);
              }}
            >
              Go there
            </PixelButton>
          </div>
        </BigPicture>
      </main>
    );
  }
  return <Asks about={about} picture={invitation.picture} called={called} apps={apps} problem={problem} ask={ask} onNotNow={notNow} onIn={onIn} />;
}

interface AsksProps extends Omit<Props, "invitation"> {
  about: api.About;
  picture: string;
  onNotNow: () => void;
}

function Asks({ about, picture, called, apps, problem, ask, onNotNow, onIn }: AsksProps) {
  const nameOf = useNameOf();
  const [name, setName] = useState(called);
  const [busy, setBusy] = useState(false);
  const [open, setOpen] = useState<app.Target[]>([]);
  /** The app you chose. Null until then. */
  const [picked, setPicked] = useState<string | null>(null);
  useEffect(() => {
    const look = () => void app.openApps().then((all) => setOpen(all ?? []));
    look();
    // Coming back to this window is when the app may have been opened.
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  }, []);

  const windows = windowsOf(open, apps);
  const exe = picked ?? appOf(about.name, apps, windows, nameOf);
  const known = apps.some((it) => it.exe === exe);

  async function join(event: FormEvent) {
    event.preventDefault();
    if (busy || !name.trim()) return;
    setBusy(true);
    let project = "";
    const joined = await ask(api.joinProject(name.trim(), exe || null).then((here) => (project = here)));
    if (joined) onIn(project, true);
    else setBusy(false);
  }

  return (
    <main className="home plan-end invitation">
      <BigPicture
        behind={picture ? <img src={picture} alt="" /> : <Wall shows="plan" dog />}
        title={
          <>
            <Name person={{ number: 1, name: about.by }} /> invites you to test {about.name}
          </>
        }
        words="You see all its test plans, notes and films, and the others see what you answer and note."
      >
        <form className="actions" onSubmit={(event) => void join(event)}>
          <input
            autoFocus
            aria-label="Your name"
            placeholder="Your name"
            autoComplete="off"
            maxLength={30}
            value={name}
            disabled={busy}
            onChange={(event) => setName(event.target.value)}
          />
          <button type="submit" className="pixel accent" disabled={busy || !name.trim()}>
            <span className="caps">{busy ? "Joining" : "Join"}</span> <kbd aria-hidden="true">Enter</kbd>
          </button>
          <button type="button" className="quiet" disabled={busy} onClick={onNotNow}>
            Not now
          </button>
        </form>
        {problem && (
          <p className="wrong" role="alert">
            {problem}
          </p>
        )}
      </BigPicture>
      <div className="tiles">
        <Tile picture={<PlanDots />} name="What you get">
          <ul className="parts">
            <li>
              <span>Test plans</span> <b>{about.plans}</b>
            </li>
            <li>
              <span>Notes</span> <b>{about.notes}</b>
            </li>
            <li>
              <span>Films</span> <b>{about.films}</b>
            </li>
          </ul>
        </Tile>
        <Tile picture={<SettingsDots page="apps" />} name="Your app">
          <select aria-label="Your app" value={exe} disabled={busy} onChange={(event) => setPicked(event.target.value)}>
            <option value="">Choose it later</option>
            <Choices label="On your list" all={apps.map(({ exe, project }) => ({ exe, name: nameOf(project) }))} />
            <Choices label="Open now" all={windows.map(({ exe, title }) => ({ exe, name: title }))} />
          </select>
          <p>
            {known
              ? `Its new notes go to ${about.name}, for everyone. The ones you have stay yours alone.`
              : `Which one ${about.name} is on this PC. Dogear records only that, for your notes.`}
          </p>
        </Tile>
        <Tile picture={<SettingsDots page="cloud" />} name="What leaves this PC">
          <p>
            Your answers and notes in {about.name}, with pictures, videos and the end of its log, its version, and your
            branch and commit. They go to the cloud copy of <Name person={{ number: 1, name: about.by }} />.
          </p>
        </Tile>
        <Tile picture={<PartDots kind="run" />} name="Commands">
          <p>A plan can have commands for this PC. You see each one first, and it only runs when you press Run.</p>
        </Tile>
      </div>
    </main>
  );
}

const Choices = ({ label, all }: { label: string; all: { exe: string; name: string }[] }) =>
  all.length > 0 && (
    <optgroup label={label}>
      {labelled(all).map((it) => (
        <option key={it.exe} value={it.exe} title={it.exe}>
          {it.label}
        </option>
      ))}
    </optgroup>
  );
