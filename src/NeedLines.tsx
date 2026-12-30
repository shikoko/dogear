import { StepDots, WarningDots } from "./dots";
import { wanted } from "./lib/needs";
import { capital } from "./lib/plans";
import type { Part } from "./planApi";
import type { Needs } from "./useNeeds";
import { Words } from "./Words";
import "./styles/needs.css";

/** What has to be so before a command runs, each with whether it is. */
export const NeedLines = ({ parts, needs }: { parts: Part[]; needs: Needs }) => parts.map((part, index) => <NeedLine key={index} part={part} needs={needs} />);

function NeedLine({ part: { need, text }, needs }: { part: Part; needs: Needs }) {
  // Dogear can't look at this one.
  if (!need) return <p className="need"><Words text={capital(text)} /></p>;
  const found = needs.found(need);
  return (
    <p className={!found ? "need" : found.met ? "need is-met" : "need is-missing"}>
      {found?.met === false ? <WarningDots /> : found !== undefined && <StepDots kind={found ? "done" : "open"} small />}
      <span>{found ? found.words : wanted(need)}</span>
    </p>
  );
}
