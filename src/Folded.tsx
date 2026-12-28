import { type ReactNode, useState } from "react";
import { DownDots, UpDots } from "./dots";

/** Rows in the sidebar that are only there once you open them. */
export function Folded({ name, children }: { name: string; children: ReactNode[] }) {
  const [open, setOpen] = useState(false);
  if (children.length === 0) return null;
  return (
    <>
      <button type="button" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? <UpDots /> : <DownDots />} <b>{name}</b> <span>{children.length}</span>
      </button>
      {open && children}
    </>
  );
}
