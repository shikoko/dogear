import type { ReactNode } from "react";
import type { Listed } from "../api";
import { BigPicture, NotePicture } from "../BigPicture";
import { PartDots, PlanDots, StatusDots, Wordmark } from "../dots";
import { Empty } from "../Empty";
import { GearIcon } from "../icons";
import { canTest, isWaiting, left, nameOf, stepsOf } from "../lib/plans";
import type { Plan } from "../planApi";
import { ProjectSwitch } from "../ProjectSwitch";
import type { Look } from "./server";
import "../styles/panels.css";
import "../styles/home.css";

interface Props {
  look: Look;
  check: Listed[];
  fresh: Listed[];
  /** How many notes are with Claude. */
  claude: number;
  plans: Plan[];
  /** By its folder. */
  onChoose: (project: string) => void;
  onCheck: (first: Listed) => void;
  onNew: () => void;
  onPlan: (plan: Plan) => void;
  onPhone: () => void;
}

/** What needs you now, as on the PC: the next note to check, and under it what else there is. */
export function HomeOnPhone({ look, check, fresh, claude, plans, onChoose, onCheck, onNew, onPlan, onPhone }: Props) {
  const projects = look.projects.map((it) => ({ folder: it.project, name: it.name, check: it.project === look.project ? check.length : 0 }));
  const [next] = check;
  const [first] = fresh;
  const plan = plans.find(canTest);
  const waiting = plan ? undefined : plans.find(isWaiting);
  const many = (count: number, what: string) => `${count} ${what}${count === 1 ? "" : "s"}`;
  return (
    <main className="home">
      <header className="top">
        <Wordmark size={2.9} />
        <button type="button" className="quiet gear" aria-label="This iPhone" onClick={onPhone}>
          <GearIcon />
        </button>
      </header>
      {projects.length > 0 && <ProjectSwitch projects={projects} project={projects.find((it) => it.folder === look.project)} onChoose={(folder) => folder && onChoose(folder)} />}
      {next && (
        <BigPicture key={next.id} behind={<NotePicture listed={next} />} count={check.length} what="to check" colour="status-check" title={next.note.text} words={next.note.fix}>
          <button type="button" className="pixel accent" onClick={() => onCheck(next)}>
            <span className="caps">Check {check.length === 1 ? "it" : many(check.length, "note")}</span>
          </button>
        </BigPicture>
      )}
      {!next && first && (
        <BigPicture key={first.id} behind={<NotePicture listed={first} />} count={fresh.length} what="new" colour="status-new" title={first.note.text}>
          <button type="button" className="pixel accent" onClick={onNew}>
            <span className="caps">See {fresh.length === 1 ? "it" : "them"}</span>
          </button>
        </BigPicture>
      )}
      {!next && !first && (
        <Empty mood="asleep" title={look.project ? "Nothing needs you now" : "No project yet"} part>
          {!look.project ? noProject(look.me.isOwner) : claude > 0 ? "Claude is still busy." : "There's no note to check, and no new one."}
        </Empty>
      )}
      <div className="next-things">
        {plan && (
          <NextThing picture={<PlanDots />} what={`Your test plan, ${stepsOf(plan).length - left(plan)} of ${stepsOf(plan).length}`} name={nameOf(plan)} onClick={() => onPlan(plan)} />
        )}
        {waiting && <NextThing picture={<PartDots kind="wait" />} what="Not ready yet" name={nameOf(waiting)} onClick={() => onPlan(waiting)} />}
      </div>
      {(claude > 0 || (next && first)) && (
        <p className="so-it-goes">
          {claude > 0 && (
            <span>
              <StatusDots status="claude" small /> Claude has {many(claude, "note")}.
            </span>
          )}
          {next && first && (
            <span>
              <StatusDots status="new" small /> {many(fresh.length, "new note")}.
            </span>
          )}
        </p>
      )}
    </main>
  );
}

const noProject = (isOwner: boolean) => (isOwner ? "Turn one on in Dogear on your PC, in Settings, under Cloud copy." : "Nobody shares a project with you any more.");

/** One more thing that needs you. All of it is the button. */
const NextThing = ({ picture, what, name, onClick }: { picture: ReactNode; what: string; name: string; onClick: () => void }) => (
  <button type="button" className="card" onClick={onClick}>
    {picture}
    <span>
      <small>{what}</small>
      <strong>{name.replaceAll("`", "")}</strong>
    </span>
  </button>
);
