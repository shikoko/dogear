import type { ReactNode } from "react";
import { Dog } from "./Dog";
import type { Mood } from "./dogPictures";
import "./styles/open-note.css";
import "./styles/pixel-button.css";
import "./styles/empty.css";

interface Props {
  mood: Mood;
  title: string;
  /** A sentence or two: why it's empty, or what to do. */
  children?: ReactNode;
  /** A button to where there is something. */
  action?: ReactNode;
  /** It's a part of a page with more on it. */
  part?: boolean;
  /** It's where the list would be, on a page that has its own title. */
  listed?: boolean;
}

/** A page with nothing on it yet. */
export function Empty({ mood, title, children, action, part, listed }: Props) {
  const Tag = part || listed ? "section" : "main";
  const Title = listed ? "h2" : "h1";
  return (
    <Tag className="empty">
      <Dog mood={mood} />
      <Title>{title}</Title>
      {children && <p>{children}</p>}
      {action && <div className="actions">{action}</div>}
    </Tag>
  );
}
