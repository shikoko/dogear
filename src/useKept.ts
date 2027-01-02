import { useState } from "react";

/** Something that's on or off, and stays so the next time Dogear opens. */
export function useKept(name: string) {
  const [on, setOn] = useState(() => localStorage.getItem(name) === "on");
  function turn(on: boolean) {
    setOn(on);
    if (on) localStorage.setItem(name, "on");
    else localStorage.removeItem(name);
  }
  return [on, turn] as const;
}
