import { PartDots } from "./dots";
import type { Asking } from "./useSure";
import { Words } from "./Words";
import "./styles/pixel-button.css";
import "./styles/sure-to-run.css";

/** Everything that a run would change, asked once before it starts. */
export const SureToRun = ({ asking: { questions } }: { asking: Asking }) => (
  <ul className="sure-to-run">
    {questions.map(({ words, steps }) => (
      <li key={words}>
        <PartDots kind="asks" small />
        <div>
          <p>
            <Words text={words} />
          </p>
          {steps.length > 0 && (
            <small>
              <Words text={steps.join(", ")} />
            </small>
          )}
        </div>
      </li>
    ))}
  </ul>
);

/** The answer to all of them. A double click on the button before it isn't one. */
export const SureButtons = ({ asking: { answer } }: { asking: Asking }) => (
  <>
    <button type="button" className="pixel accent" aria-keyshortcuts="Y" onClick={(event) => event.detail < 2 && answer(true)}>
      <span className="caps">Yes, start it</span> <kbd aria-hidden="true">Y</kbd>
    </button>
    <button type="button" className="pixel" aria-keyshortcuts="N" onClick={() => answer(false)}>
      <span className="caps">No</span> <kbd aria-hidden="true">N</kbd>
    </button>
  </>
);
