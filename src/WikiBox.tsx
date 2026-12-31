import { useCallback, useState } from "react";
import type { Listed, NoteView, OnWiki } from "./api";
import { BoxKey } from "./BoxKey";
import { BoxPages } from "./BoxPages";
import { PartDots } from "./dots";
import { markOf, notesOf } from "./lib/wiki";
import { pictureOf } from "./lib/wikiPictures";
import { MadeHere } from "./MadeHere";
import { NoKeys } from "./NoKeys";
import { PageLinks } from "./PageLink";
import { PageSteps } from "./PageSteps";
import { RunDots } from "./RunState";
import { type Buttons, PLACE } from "./useActions";
import { useKeys } from "./useKeys";
import { Linked } from "./useLinking";
import { type PageProps, usePage } from "./usePage";
import { type Page, turnPage } from "./wikiApi";
import { WikiText } from "./WikiText";
import { writeOnStep } from "./planApi";
import "./styles/step-box.css";
import "./styles/box-run.css";
import "./styles/wiki-box.css";

interface Props {
  on: OnWiki;
  note: NoteView;
  /** Every project's. Null until they're read for the first time. */
  pages: Page[] | null;
  notes: Listed[];
  change: PageProps["change"];
  /** Another page shows, or without a name the list. */
  onTurn: (name: string) => void;
  onClose: () => void;
}

/** The project's wiki in the small box over the app: the list that finds a page, or the page that's open. */
export function WikiBox({ on, note, pages, notes, change, onTurn, onClose }: Props) {
  /** The pages you came from, the last one at the end. The list has no name. */
  const [before, setBefore] = useState<string[]>([]);
  const its = pages?.filter((it) => it.project === on.project && !it.archived);
  const page = its?.find((it) => it.name === on.page);
  const { project } = on;
  /** The box doesn't wait for the app, which only has to know it for the next time. */
  const show = useCallback(
    (name: string) => {
      onTurn(name);
      void turnPage(project, name);
    },
    [project, onTurn],
  );
  const turn = useCallback(
    (name: string) => {
      setBefore((all) => [...all, on.page]);
      show(name);
    },
    [on.page, show],
  );
  function back() {
    setBefore(before.slice(0, -1));
    show(before.at(-1) ?? "");
  }
  if (!its) return null;
  if (page) {
    return (
      <PageInBox
        key={page.name}
        page={page}
        pages={its}
        running={note.running}
        change={change}
        onPage={turn}
        notes={notesOf(page, notes).todo}
        shortcut={note.wikiShortcut}
        onBack={back}
        onFind={() => turn("")}
        onClose={onClose}
      />
    );
  }
  return (
    <>
      <div className="middle">
        <div className="now on-wiki">
          <strong>
            <span>Wiki</span>
          </strong>
          <div className="what">
            <div className="all">
              <BoxPages pages={its} area={on.area} onPick={turn} />
            </div>
          </div>
        </div>
      </div>
      <footer>
        <NoKeys shortcut={note.wikiShortcut} />
        <span>
          <kbd>↑</kbd> <kbd>↓</kbd> Choose
        </span>
        <span>
          <kbd>Enter</kbd> Open
        </span>
        <BoxKey name="Esc" words="Close" onClick={onClose} />
      </footer>
    </>
  );
}

interface PageInBoxProps extends PageProps {
  /** The ones that are still to do. */
  notes: Listed[];
  shortcut: string;
  onBack: () => void;
  onFind: () => void;
  onClose: () => void;
}

/** A page over the app: what it says scrolls, and its buttons stay under it. */
function PageInBox({ notes, shortcut, onBack, onFind, onClose, ...its }: PageInBoxProps) {
  const { page, running } = its;
  const { news, buttons, linking, old, from, keys } = usePage(its, true);
  const [problem, setProblem] = useState("");
  const { stopped, asking } = buttons;
  const write = () => void writeOnStep().catch((reason: unknown) => setProblem(String(reason)));
  useKeys(asking ? keys : { ...keys, w: write, "/": onFind, "ctrl+f": onFind, arrowleft: onBack });

  const [picture] = page.pictures;
  const alert = problem || stopped?.why || old;
  const mark = news.isNew ? "New" : news.changes.length > 0 ? "Changed" : markOf(page);
  return (
    <Linked value={linking}>
      <div className="middle">
        <div className="now on-wiki">
          <strong>
            <span>{page.kind}</span>
            {mark && <b>{mark}</b>}
            {page.where && (
              <span className="takes">
                <PartDots kind="there" small />
                <span>{page.where}</span>
              </span>
            )}
          </strong>
          <div className="what long">
            <div className="all">
              {picture && <img className="its-picture" src={pictureOf(page, picture.file)} alt={picture.words || page.title} />}
              <p className="its-title">{page.title}</p>
              {news.changes.map((it) => (
                <p className="its-news" key={it.at}>
                  {it.words}
                </p>
              ))}
              {page.unreadable && <p role="alert">{page.unreadable}</p>}
              {page.about && <WikiText text={page.about} />}
              <MadeHere notes={notes} />
              {page.sections
                .filter((section) => section.what !== "actions" || section.text)
                .map((section, index) => (
                  <section key={index}>
                    {section.name && <h2>{section.name}</h2>}
                    {section.steps.length > 0 ? <PageSteps project={page.project} parts={section.steps} running={running} /> : <WikiText text={section.text} />}
                  </section>
                ))}
              {from.length > 0 && (
                <section>
                  <h2>Pages that link here</h2>
                  <PageLinks pages={from} />
                </section>
              )}
            </div>
          </div>
          {asking ? (
            <div className="part asks">
              <PartDots kind="asks" small />
              <p>{asking.action.sure}</p>
            </div>
          ) : (
            <BoxActions buttons={buttons} />
          )}
        </div>
      </div>
      <footer>
        {alert && <span role="alert">{alert}</span>}
        <NoKeys shortcut={shortcut} />
        {asking ? (
          <>
            <BoxKey name="Y" words="Yes" onClick={keys.y} />
            <BoxKey name="N" words="No" onClick={keys.n} />
          </>
        ) : (
          <>
            {buttons.goes && <BoxKey name="T" words="Go there" busy={buttons.went(PLACE) === "running"} onClick={keys.t} />}
            <BoxKey name="W" words="Add a note" onClick={write} />
            <BoxKey name="/" words="Find a page" onClick={onFind} />
            <BoxKey name="Esc" words="Close" onClick={onClose} />
            <span className="end">
              <BoxKey name="←" label="Back" onClick={onBack} />
            </span>
          </>
        )}
      </footer>
    </Linked>
  );
}

/** What a button says about itself while it's not only its name. */
const SAID = { running: "is running", worked: "worked" };

/** The page's buttons, each with its number. */
const BoxActions = ({ buttons }: { buttons: Buttons }) =>
  buttons.all.length > 0 && (
    <div className="commands its-actions">
      {buttons.all.map((action, index) => {
        const went = buttons.went(index + 1);
        return (
          <button
            type="button"
            key={index}
            className={went ? `command runs is-${went}` : "command runs"}
            title={action.name}
            aria-label={`${index + 1} ${action.name}${went ? ` ${SAID[went]}` : ""}`}
            aria-busy={went === "running"}
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => buttons.press(index + 1)}
          >
            <kbd>{index + 1}</kbd> <span className="caps">{action.name}</span>
            {went && <RunDots state={went} small />}
          </button>
        );
      })}
    </div>
  );
