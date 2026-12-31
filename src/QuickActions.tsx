import { RunDots } from "./RunState";
import { ThereButton } from "./ThereButton";
import { type Buttons, PLACE } from "./useActions";
import type { Page } from "./wikiApi";
import "./styles/pixel-button.css";
import "./styles/quick-actions.css";

interface Props {
  page: Page;
  buttons: Buttons;
}

/** What a page's button says about itself while it's not only its name. */
const SAID = { running: "is running", worked: "worked" };

/** The buttons of a page in the notebook: beside what it says, or under it in a small window. They stay in sight, however
 *  long the page is. */
export function QuickActions({ page, buttons }: Props) {
  const { all, stopped, asking } = buttons;
  if (all.length === 0) return null;
  return (
    <section className="actions quick-actions" aria-label="Quick actions">
      <h2>Quick actions</h2>
      {stopped && (
        <p className="why-not" role="alert">
          {stopped.key !== PLACE && all.length > 1 && <b>{all[stopped.key - 1]?.name}: </b>}
          {stopped.why}
        </p>
      )}
      {asking ? (
        <>
          <p className="asks">{asking.action.sure}</p>
          <button type="button" className="pixel" aria-keyshortcuts="Y" onClick={(event) => event.detail < 2 && buttons.answer(true)}>
            <span className="caps">Yes</span> <kbd aria-hidden="true">Y</kbd>
          </button>
          <button type="button" className="pixel" aria-keyshortcuts="N" onClick={() => buttons.answer(false)}>
            <span className="caps">No</span> <kbd aria-hidden="true">N</kbd>
          </button>
        </>
      ) : (
        all.map((action, index) => {
          const [key, went] = [index + 1, buttons.went(index + 1)];
          return (
            <button
              type="button"
              className={went ? `pixel is-${went}` : "pixel"}
              key={`${page.name} ${key}`}
              aria-keyshortcuts={String(key)}
              title={action.name}
              aria-label={went ? `${action.name} ${SAID[went]}` : undefined}
              aria-busy={went === "running"}
              onClick={() => buttons.press(key)}
            >
              {went ? <RunDots state={went} small /> : <kbd aria-hidden="true">{key}</kbd>}
              <span className="caps">{action.name}</span>
            </button>
          );
        })
      )}
    </section>
  );
}

/** Beside where the page's place is. T does the same. */
export function GoToPlace({ page, buttons }: Props) {
  if (!buttons.goes) return null;
  const why = buttons.stopped?.key === PLACE && buttons.all.length === 0 ? buttons.stopped.why : "";
  return (
    <>
      <ThereButton way={{ project: page.project, note: "", command: "", goes: true }} went={buttons.went(PLACE)} isT onClick={() => buttons.press(PLACE)} />
      {why && (
        <p className="why-not" role="alert">
          {why}
        </p>
      )}
    </>
  );
}
