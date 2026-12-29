import { Fragment } from "react";
import { PeopleDots } from "./dots";
import { hasOthersAnswers, howFarIs, othersLeft } from "./lib/each";
import { colourOf, personOf } from "./lib/people";
import { Name } from "./Name";
import type { Plan, Testers } from "./planApi";
import { Tile } from "./Tile";
import { useShared } from "./useWho";
import "./styles/chips.css";
import "./styles/each.css";

/** What it's kept as: a word, or somebody's number. */
const keptAs = (testers: Testers) => (testers.who === "one" ? String(testers.number) : testers.who);

const says = (testers: Testers, me: number) => {
  if (testers.who === "everyone") return "It doesn't lock. Each of you says what you think.";
  if (testers.who === "anyone") return "Whoever starts it first.";
  return `${testers.number === me ? "The others see that it's yours." : "It says so in the list."} Anyone can still start it.`;
};

/** Who tests the plan, on its first page. You can choose that until somebody has answered something. */
export function WhoTests({ plan, onChoose }: { plan: Plan; onChoose: (testers: string) => void }) {
  const shared = useShared(plan.project);
  if (!shared || shared.members.length < 2) return null;
  if (Object.keys(plan.answers).length > 0 || hasOthersAnswers(plan)) {
    if (!plan.each) return null;
    return (
      <Tile picture={<PeopleDots />} name="Everyone tests it">
        <ul className="how-far">
          {plan.each.others.filter((it) => it.asked).map((it) => (
            <li key={it.number}>
              <Name person={it} /> {howFarIs(it)}
            </li>
          ))}
        </ul>
      </Tile>
    );
  }
  const others = shared.members.filter((it) => it.person !== shared.me).map((it) => personOf(shared, it.person));
  const chip = (kept: string, words: string, person?: number) => (
    <button
      key={kept}
      type="button"
      className={person ? `chip person-${colourOf(person)}` : "chip"}
      aria-pressed={keptAs(plan.testers) === kept}
      onClick={() => onChoose(kept)}
    >
      <span>{words}</span>
    </button>
  );
  return (
    <Tile picture={<PeopleDots />} name="Who tests it">
      <div className="chips testers">
        {chip("anyone", "Anyone")}
        {chip(String(shared.me), "You", shared.me)}
        {others.map((it) => chip(String(it.number), it.name, it.number))}
        {chip("everyone", "Everyone")}
      </div>
      <p>{says(plan.testers, shared.me)}</p>
    </Tile>
  );
}

/** Whoever isn't finished with a plan that you're done with: "Ana has 2 steps left, and Tom hasn't started." */
export const StillAtIt = ({ plan }: { plan: Plan }) =>
  othersLeft(plan).map((it, index, all) => (
    <Fragment key={it.number}>
      {index > 0 && (index === all.length - 1 ? ", and " : ", ")}
      <Name person={it} /> {howFarIs(it)}
      {index === all.length - 1 && "."}
    </Fragment>
  ));

/** Who a plan is for, in a list of them. */
export function MeantFor({ plan: { project, testers } }: { plan: Plan }) {
  const shared = useShared(project);
  if (!shared || testers.who === "anyone") return null;
  if (testers.who === "everyone") return <>For everyone</>;
  return (
    <>
      For <Name person={testers} you={testers.number === shared.me} />
    </>
  );
}
