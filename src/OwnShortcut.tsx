import { type ReactNode, useState } from "react";
import { ShortcutField } from "./ShortcutField";

interface Props {
  name: string;
  dots: ReactNode;
  /** Empty if you don't want one. */
  shortcut: string;
  set: (keys: string) => Promise<void>;
  change: (asked: Promise<void>) => Promise<boolean>;
  /** What it does. */
  children: ReactNode;
}

/** A shortcut that you can do without: for the step of your test plan, or for the wiki. */
export function OwnShortcut({ name, dots, shortcut, set, change, children }: Props) {
  const [problem, setProblem] = useState("");

  const choose = (keys: string) => {
    setProblem("");
    void change(set(keys).catch((reason: unknown) => setProblem(String(reason))));
  };

  return (
    <div className="choice own-shortcut" role="group" aria-label={name}>
      <span>
        {dots} <span className="caps">{name}</span>
      </span>
      <div>
        <ShortcutField key={shortcut} name={name} shortcut={shortcut} optional onChange={choose} />
        {shortcut && (
          <button type="button" className="quiet" onClick={() => choose("")}>
            Turn it off
          </button>
        )}
      </div>
      {problem ? (
        <p className="wrong" role="alert">
          {problem}
        </p>
      ) : (
        <p>{children}</p>
      )}
    </div>
  );
}
