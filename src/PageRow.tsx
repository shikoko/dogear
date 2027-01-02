import { type Found, markOf } from "./lib/wiki";
import { useNameOf } from "./useNameOf";
import type { Page } from "./wikiApi";

interface Props {
  page: Page;
  hit?: Found | undefined;
  /** The one that Enter opens. */
  on?: boolean;
  mixed: boolean;
  onOpen: (page: Page) => void;
}

/** A page in a list, with where the words are that you're looking for. */
export function PageRow({ page, hit, on, mixed, onOpen }: Props) {
  const nameOf = useNameOf();
  const mark = markOf(page);
  const under = [mixed && nameOf(page.project), hit && page.kind].filter(Boolean).join(", ");
  return (
    <button type="button" className="page-row" aria-current={on} title={page.title} onClick={() => onOpen(page)}>
      <b>{page.title}</b>
      {mark && <span className="to-see">{mark}</span>}
      {under && <small>{under}</small>}
      {hit?.around && (
        <small className="around">
          {hit.around.before}
          <mark>{hit.around.words}</mark>
          {hit.around.after}
        </small>
      )}
    </button>
  );
}
