import { useState } from "react";
import { CopyDots } from "./dots";
import { copyText } from "./lib/clipboard";
import "./styles/chips.css";

interface Props {
  /** What to paste (lib/asking.ts). */
  text: string;
  /** What it's about: "step". */
  what: string;
  change: (asked: Promise<void>) => Promise<boolean>;
  /** It's behind the button with the three dots, where it's beside other things to copy. */
  inMenu?: boolean;
}

/** Copies which step, plan or test case this is, so that you can ask Claude about it. */
export function CopyForClaude({ text, what, change, inMenu = false }: Props) {
  /** What was copied. Another step isn't. */
  const [copied, setCopied] = useState("");
  const words = copied === text ? "Copied. Paste it to Claude" : inMenu ? `Copy the ${what} for Claude` : "Copy for Claude";
  return (
    <button
      type="button"
      className={inMenu ? undefined : "chip quiet"}
      title={`Copies which ${what} this is, so you can ask Claude about it`}
      aria-label={words}
      onClick={(event) => {
        // A menu stays open, as it says here that it's copied.
        event.stopPropagation();
        void change(copyText(text)).then((worked) => worked && setCopied(text));
      }}
    >
      <CopyDots small={!inMenu} /> <span role="status">{words}</span>
    </button>
  );
}
