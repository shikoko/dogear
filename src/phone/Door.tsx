import { type ReactNode, useState } from "react";
import { Dog } from "../Dog";
import type { Mood } from "../dogPictures";
import { LockDots, Wordmark } from "../dots";
import { PixelButton } from "../PixelButton";
import type { PhoneNow } from "./usePhone";
import "./styles/door.css";

interface PageProps {
  mood?: Mood;
  title: ReactNode;
  children?: ReactNode;
  /** What didn't work. */
  problem?: string;
}

/** One thing in the middle of the screen, as the page of an invitation has it. */
const Alone = ({ mood, title, children, problem }: PageProps) => (
  <main className="door">
    <Wordmark size={2.9} />
    <div className="middle">
      {mood && <Dog mood={mood} />}
      <h1>{title}</h1>
      {children}
      {problem && (
        <p className="wrong" role="alert">
          {problem}
        </p>
      )}
    </div>
  </main>
);

/** What's in front of Dogear on the iPhone: the page that the code opens, Face ID, and what anybody else sees. */
export function Door({ phone }: { phone: PhoneNow }) {
  const { door, problem } = phone;
  if (door === "starting") {
    return (
      <main className="door" aria-busy="true">
        <Wordmark size={2.9} />
      </main>
    );
  }
  if (door === "safari") return <ToHomeScreen />;
  if (door === "offer") {
    return (
      <Alone mood="happy" title="Lock it with Face ID" problem={problem}>
        <p>Your iPhone asks for it when you come back to Dogear after 5 minutes. Until then, nothing is sent to it.</p>
        <PixelButton accent onClick={() => void phone.lock(true)}>
          Turn on Face ID
        </PixelButton>
        <button type="button" className="quiet" onClick={phone.notNow}>
          Not now
        </button>
      </Alone>
    );
  }
  if (door === "locked") {
    return (
      <Alone title="Dogear is locked" problem={problem}>
        <div className="lock">
          <LockDots />
        </div>
        <PixelButton accent onClick={() => void phone.unlock()}>
          Unlock with Face ID
        </PixelButton>
      </Alone>
    );
  }
  if (door === "stuck") {
    return (
      <Alone mood="asleep" title={problem ? "That didn't work" : "No internet"} problem={problem}>
        {!problem && <p>Nothing of Dogear stays on your iPhone, so it can only show you something with the internet.</p>}
        <PixelButton accent onClick={() => void phone.begin()}>
          Try again
        </PixelButton>
      </Alone>
    );
  }
  return <Private {...phone} />;
}

/** What everyone sees who isn't let in, and where you type the letters. */
function Private({ wasIn, problem, letIn }: PhoneNow) {
  const [letters, setLetters] = useState("");
  const [asking, setAsking] = useState(false);
  const title = wasIn ? "This iPhone was taken out" : "This Dogear is private";
  async function enter() {
    setAsking(true);
    await letIn({ letters });
    setAsking(false);
  }
  return (
    <Alone mood="asleep" title={title} problem={problem}>
      <p>
        {wasIn
          ? "Nothing of Dogear is on it any more. To come back, make a new code in Dogear on your PC, and type the letters under it."
          : "Scan the code in Dogear on your PC, or type the letters under it."}
      </p>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void enter();
        }}
      >
        <input
          aria-label="The letters under the code"
          placeholder="The letters under the code"
          autoComplete="off"
          autoCapitalize="characters"
          autoCorrect="off"
          spellCheck={false}
          enterKeyHint="go"
          maxLength={20}
          value={letters}
          onChange={(event) => setLetters(event.target.value)}
        />
        <PixelButton accent submits disabled={asking || !letters.trim()}>
          Let me in
        </PixelButton>
      </form>
    </Alone>
  );
}

/** In Safari, after you scanned the code. Dogear on the Home Screen has nothing around it, and keeps its own key. */
const ToHomeScreen = () => (
  <Alone mood="happy" title="Put Dogear on your iPhone">
    <ol className="ways-in">
      <li>
        Tap <Share /> <b>Share</b>
      </li>
      <li>
        Choose <b>Add to Home Screen</b>
      </li>
      <li>
        Open <b>Dogear</b> from there
      </li>
    </ol>
    <p className="letters-too">If it asks for letters, type the ones under the code.</p>
  </Alone>
);

/** The iPhone's own sign for it, so that you can find it. */
const Share = () => (
  <svg className="share" width="17" height="21" viewBox="0 0 17 21" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d="M5.5 7.5H2.8A1.3 1.3 0 0 0 1.5 8.8v9.4a1.3 1.3 0 0 0 1.3 1.3h11.4a1.3 1.3 0 0 0 1.3-1.3V8.8a1.3 1.3 0 0 0-1.3-1.3h-2.7M8.5 13V1.5M5 4.8l3.5-3.3L12 4.8" />
  </svg>
);
