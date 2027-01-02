import { useLayoutEffect, useRef } from "react";

/** How far each list was scrolled. */
const places = new Map<string, number>();

/** A list is where you left it when you come back to it. */
export function useScroll(name: string) {
  const list = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    const box = list.current;
    if (!box) return;
    box.scrollTop = places.get(name) ?? 0;
    const keep = () => void places.set(name, box.scrollTop);
    box.addEventListener("scroll", keep, { passive: true });
    return () => box.removeEventListener("scroll", keep);
  }, [name]);
  return list;
}

/** Another project has other lists. */
export const scrollToTop = () => places.clear();
