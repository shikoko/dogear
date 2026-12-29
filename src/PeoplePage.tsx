import { useState } from "react";
import { InviteFirst } from "./InviteFirst";
import { copyText } from "./lib/clipboard";
import { sharerOf } from "./lib/people";
import { Members } from "./Members";
import { Name } from "./Name";
import * as api from "./peopleApi";
import { PixelButton } from "./PixelButton";
import { Sure } from "./Sure";
import type { PeopleNow } from "./usePeople";
import "./styles/page-top.css";
import "./styles/settings.css";
import "./styles/cloud.css";
import "./styles/people.css";

interface Props extends Omit<PeopleNow, "invitation"> {
  /** Its folder's name, and what you call it. */
  project: string;
  name: string;
  /** To the settings of the cloud copy. */
  onSetUp: () => void;
}

/** The people in a project: inviting them, and who's in it. */
export function PeoplePage({ project, name, now, problem, ask, onSetUp }: Props) {
  /** The last invitation that you made here. */
  const [link, setLink] = useState("");
  const [copied, setCopied] = useState(false);
  const [busy, setBusy] = useState(false);
  const shared = now.projects.find((it) => it.project === project);

  const copy = (link: string) => copyText(link).then(() => setCopied(true));
  async function invite(called: string) {
    setBusy(true);
    setCopied(false);
    const made = api.invite(project, called).then((link) => {
      setLink(link);
      return copy(link);
    });
    await ask(made);
    setBusy(false);
  }

  return (
    <main className="settings">
      <header className="page-top">
        <h1>People in {name}</h1>
      </header>
      <div className="cards">
        {!shared && (
          <InviteFirst name={name} called={now.called} canShare={now.canShare} busy={busy} problem={problem} onSetUp={onSetUp} onInvite={(it) => void invite(it)} />
        )}
        {shared && <Members shared={shared} problem={problem} ask={ask} />}
        {shared?.mine && (
          <>
            <div className="choice cloud">
              <span>{link ? "The invitation" : "Invite someone else"}</span>
              <p>{link ? "Paste it in any chat. It works for one person, so make another one for someone else." : "Each invitation is for one person, and works for 7 days."}</p>
              <div className="row">
                {link && (
                  <PixelButton accent copies onClick={() => void ask(copy(link))}>
                    {copied ? "Copied" : "Copy the invitation"}
                  </PixelButton>
                )}
                <PixelButton copies={!link} disabled={busy} onClick={() => void invite(now.called)}>
                  {link ? "Make another one" : busy ? "Making the invitation" : "Copy an invitation"}
                </PixelButton>
              </div>
            </div>
            <div className="about-cloud">
              <Sure
                words="If you remove someone, what they answered and noted stays. Their PC won't have the project any more."
                about="Nobody else has the project then. It stays on this PC and in your cloud copy, with what the others added."
                does="Stop sharing"
                yes="Stop sharing it"
                no="Keep sharing"
                onYes={() => void ask(api.stopSharing(project))}
              />
            </div>
          </>
        )}
        {shared && !shared.mine && (
          <div className="choice cloud">
            <span>Leave</span>
            <Sure
              words={
                <>
                  What you answered and noted stays with <Name person={sharerOf(shared)} />. This PC won&apos;t have the project any more.
                </>
              }
              about="What's here goes to the Recycle Bin. You need a new invitation to come back."
              does={`Leave ${name}`}
              yes="Leave"
              no="Stay"
              onYes={() => void ask(api.leaveProject(project))}
            />
          </div>
        )}
      </div>
    </main>
  );
}
