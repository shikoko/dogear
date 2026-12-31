import { useLinking } from "./useLinking";
import type { Page } from "./wikiApi";
import "./styles/page-link.css";

/** A link to a page of the wiki. Its words are the page's title if it has none of its own. */
export function PageLink({ to, text }: { to: string; text: string }) {
  const linking = useLinking();
  const title = linking?.titles.get(to);
  const words = text || title || to.replaceAll("-", " ");
  if (!linking) return words;
  if (title === undefined) {
    return (
      <span className="not-written">
        {words} <small>not written yet</small>
      </span>
    );
  }
  return (
    <a
      href={`#${to}`}
      className="page-link"
      title={title === words ? undefined : title}
      onClick={(event) => {
        event.preventDefault();
        linking.onPage(to);
      }}
    >
      {words}
    </a>
  );
}

/** The pages that link to a page. */
export const PageLinks = ({ pages }: { pages: Page[] }) => (
  <p className="from-pages">
    {pages.map((it) => (
      <PageLink key={it.name} to={it.name} text={it.title} />
    ))}
  </p>
);
