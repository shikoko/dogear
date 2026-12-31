import { useEffect, useState } from "react";
import * as api from "./api";
import { type Page, pages as readPages } from "./wikiApi";

/** The pages for the small box, and the notes that belong to them. They're read when the box needs them, and then kept, so
 *  that it has the ones from the last time until the new ones are there. */
export function useBoxPages(needed: boolean, number: number | undefined) {
  const [pages, setPages] = useState<Page[] | null>(null);
  const [notes, setNotes] = useState<api.Listed[]>([]);
  useEffect(() => {
    if (!needed) return;
    let over = false;
    async function read() {
      // The pages first, as the box is empty until they're there.
      const pages = await readPages().catch(() => []);
      if (over) return;
      setPages(pages);
      const notes = await api.notes().catch(() => []);
      if (!over) setNotes(notes);
    }
    void read();
    const listening = api.onChanged(() => void read());
    return () => {
      over = true;
      void listening.then((stop) => stop());
    };
  }, [needed, number]);
  return { pages, notes };
}
