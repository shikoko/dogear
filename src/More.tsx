import { type FocusEvent, type ReactNode, useRef, useState } from "react";
import { MoreDots } from "./dots";
import "./styles/more.css";

interface Props {
  /** It opens over the button, and not under it. */
  up?: boolean;
  /** Buttons, with an icon and words. */
  children: ReactNode;
}

/** What you seldom need, behind one button. */
export function More({ up = false, children }: Props) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const onLeave = (event: FocusEvent<HTMLElement>) => !event.currentTarget.contains(event.relatedTarget) && setOpen(false);
  function close() {
    setOpen(false);
    button.current?.focus({ preventScroll: true });
  }
  return (
    <span
      className={up ? "more up" : "more"}
      onBlur={onLeave}
      onKeyDown={(event) => {
        if (event.key !== "Escape" || !open) return;
        event.stopPropagation();
        close();
      }}
    >
      <button ref={button} type="button" title="More" aria-label="More" aria-expanded={open} onClick={() => setOpen(!open)}>
        <MoreDots />
      </button>
      {open && (
        <span className="menu" onClick={close}>
          {children}
        </span>
      )}
    </span>
  );
}
