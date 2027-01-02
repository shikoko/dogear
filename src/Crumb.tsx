import type { ReactNode } from "react";
import { BackDots } from "./dots";
import { type Back, useBack } from "./useBack";
import "./styles/crumb.css";
import "./styles/pixel-button.css";

interface Props {
  /** Another way back than the page's own. */
  back?: Back | undefined;
  /** What's open. */
  title?: ReactNode;
  /** On the right. */
  children?: ReactNode;
}

/** Over what's open: the way back, and what you can do with all of it. */
export function Crumb({ back, title, children }: Props) {
  const own = useBack();
  const to = back ?? own;
  return (
    <header className="crumb">
      {to && (
        <button type="button" className="pixel go-back" title={`Back to ${to.to}`} onClick={to.onBack}>
          <BackDots /> <span className="caps">{to.to}</span>
        </button>
      )}
      {title}
      <div className="tail">{children}</div>
    </header>
  );
}
