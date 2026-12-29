import { Fragment } from "react";
import { Steer } from "./AnswerBar";
import { Name } from "./Name";
import type { Plan } from "./planApi";
import "./styles/pixel-button.css";
import "./styles/taken.css";

/** Whoever does git in the plan's project. */
export const Gits = ({ plan }: { plan: Plan }) =>
  plan.forGit.map((person, index) => (
    <Fragment key={person.number}>
      {index > 0 && " or "}
      <Name person={person} />
    </Fragment>
  ));

/** Under the title of a step that isn't yours. */
export const ForOther = ({ plan }: { plan: Plan }) => (
  <p className="for-other">
    <Gits plan={plan} /> does this one. You can go on without it.
  </p>
);

interface Props {
  onGoOn: () => void;
  onBack: (() => void) | undefined;
  onNext: (() => void) | undefined;
}

/** In the place of the answers. */
export const ForOtherBar = ({ onGoOn, onBack, onNext }: Props) => (
  <div className="answer">
    <div className="actions">
      <button type="button" className="pixel accent" aria-keyshortcuts="Enter" onClick={onGoOn}>
        <span className="caps">Go on without it</span> <kbd aria-hidden="true">Enter</kbd>
      </button>
      <span className="tail">
        <Steer onBack={onBack} onNext={onNext} />
      </span>
    </div>
  </div>
);
