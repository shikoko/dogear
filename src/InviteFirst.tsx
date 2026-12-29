import { type ReactNode, useState } from "react";
import { Name } from "./Name";
import { PixelButton } from "./PixelButton";

interface Props {
  /** What you call the project. */
  name: string;
  /** What you're called, if you've said it. */
  called: string;
  /** Your cloud copy is on. */
  canShare: boolean;
  busy: boolean;
  problem: string;
  onSetUp: () => void;
  onInvite: (called: string) => void;
}

/** The first invitation to a project: who you are, and then the link to send. */
export function InviteFirst({ name, called, canShare, busy, problem, onSetUp, onInvite }: Props) {
  const [typed, setTyped] = useState<string | null>(null);
  const me = (typed ?? called).trim();
  const first = canShare ? 0 : 1;
  return (
    <>
      <div className="choice cloud wide">
        <span>Invite someone</span>
        <form
          onSubmit={(event) => {
            event.preventDefault();
            if (canShare && me && !busy) onInvite(me);
          }}
        >
          <ol>
            {!canShare && (
              <Step number={1} title="Set up the cloud copy" about="That's how the others get the project. It's free, and only you need it.">
                <PixelButton accent onClick={onSetUp}>
                  Set it up
                </PixelButton>
              </Step>
            )}
            <Step number={first + 1} title="Say who you are" about="This label is on your answers and notes, in all your projects.">
              <input
                aria-label="Your name"
                placeholder="Your name"
                autoComplete="off"
                maxLength={30}
                value={typed ?? called}
                disabled={!canShare}
                onChange={(event) => setTyped(event.target.value)}
              />
              {me && <Name person={{ number: 1, name: me }} />}
            </Step>
            <Step number={first + 2} title="Send the invitation" about="It's a link, for any chat. It works for one person, for 7 days.">
              <PixelButton accent={canShare} copies submits disabled={!canShare || !me || busy}>
                {busy ? "Making the invitation" : "Copy the invitation"}
              </PixelButton>
            </Step>
          </ol>
        </form>
        {problem && (
          <p className="wrong" role="alert">
            {problem}
          </p>
        )}
      </div>
      <div className="choice cloud">
        <span>How it works</span>
        <p>
          <b>They see everything in {name}:</b> its test plans, notes and films. You see theirs.
        </p>
        <p>
          <b>Anyone can start any test plan.</b> Starting it locks it for the others.
        </p>
        <p>
          <b>They need only Dogear.</b> No Cloudflare account and no card. What they add counts in your free 9 GB.
        </p>
        <p>Your other projects stay yours alone.</p>
      </div>
    </>
  );
}

const Step = ({ number, title, about, children }: { number: number; title: string; about: string; children: ReactNode }) => (
  <li>
    <i>{number}</i>
    <b>{title}</b>
    <p>{about}</p>
    <div className="row">{children}</div>
  </li>
);
