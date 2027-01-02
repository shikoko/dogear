import { useMemo, useState } from "react";
import type { Listed, Status } from "../api";
import { byBranch, nextAfter } from "../lib/checking";
import { keyOf as caseKey } from "../lib/cases";
import { keyOf } from "../lib/notes";
import { canTest, keyOf as planKey } from "../lib/plans";
import { inRounds, isRound, type Round } from "../lib/rounds";
import { isNews, keyOf as pageKey } from "../lib/wiki";
import type { Plan } from "../planApi";
import { RoundPage } from "../RoundPage";
import { WayBack } from "../useBack";
import { Names } from "../useNameOf";
import { Shared } from "../useWho";
import { WikiThere } from "../useWiki";
import type { Page } from "../wikiApi";
import { Around } from "./Around";
import { CaseOnPhone, CasesOnPhone } from "./CasesOnPhone";
import { Door } from "./Door";
import { Gone } from "./Gone";
import { HomeOnPhone } from "./HomeOnPhone";
import { NewNote } from "./NewNote";
import { NoteOnPhone } from "./NoteOnPhone";
import { NotesOnPhone } from "./NotesOnPhone";
import { PlanOnPhone, PlansOnPhone } from "./PlansOnPhone";
import type { Look, Seen } from "./server";
import { ThisPhone } from "./ThisPhone";
import { useKeyboard } from "./useKeyboard";
import { type PhoneNow, usePhone } from "./usePhone";
import { type Place, type Spot, useWay } from "./useWay";
import { PageOnPhone, WikiOnPhone } from "./WikiOnPhone";

const NOTHING: Seen = { notes: [], plans: [], pages: [], cases: [] };
const NAMES: Record<Place, string> = { home: "Home", notes: "Notes", plans: "Test plans", wiki: "Wiki", cases: "Test cases" };
const OPENED: Record<Spot["is"], string> = { note: "The note", plan: "The plan", round: "The round", page: "The page", case: "The test case", phone: "This iPhone", "new-note": "New note" };

/** What you said about a note last, to take it back where you are since. */
export interface JustSaid {
  /** As it was before. */
  listed: Listed;
  isWrong: boolean;
  /** The key of the note that came after it. Empty for the list. */
  at: string;
}

/** Dogear on an iPhone. */
export function Phone() {
  const phone = usePhone();
  useKeyboard();
  return (
    <div className="phone">
      {phone.door === "in" && phone.look ? <Inside phone={phone} look={phone.look} /> : <Door phone={phone} />}
    </div>
  );
}

function Inside({ phone, look }: { phone: PhoneNow; look: Look }) {
  const way = useWay();
  const [tab, setTab] = useState<Status>("check");
  const [said, setSaid] = useState<JustSaid | null>(null);
  const { me, projects, project, people } = look;
  const { notes, plans, pages, cases } = look.seen ?? NOTHING;
  const inUse = useMemo(() => pages.filter((it) => !it.archived), [pages]);
  const names = useMemo(() => Object.fromEntries(projects.map((it) => [it.project, it.name])), [projects]);
  const shared = useMemo(
    () => (people.length > 1 ? [{ project, mine: me.isOwner, at: "", me: me.number, people: people.map((it) => ({ ...it, was: [] })), members: [], invited: [], waiting: 0, left: 0, offline: false, problem: "" }] : []),
    [people, project, me],
  );
  /** The notes on a branch come one after another, as on the PC. */
  const of = (status: Status) => {
    const all = notes.filter((it) => it.note.status === status);
    return status === "check" ? byBranch(all).flatMap((it) => it.notes) : all;
  };
  const check = of("check");

  const { open } = way;
  const openNote = (it: Listed) => open({ is: "note", key: keyOf(it) });
  const openPlan = (it: Plan) => open({ is: "plan", key: planKey(it) });
  const openPage = (it: Page) => open({ is: "page", key: pageKey(it) });

  /** You answered a note, so the next one comes that waits. */
  function goOn(listed: Listed, isWrong: boolean) {
    const next = nextAfter(check, listed);
    const now = { listed, isWrong, at: next ? keyOf(next) : "" };
    setSaid(now);
    // That it's wrong is sent already, as you typed why.
    if (!isWrong) void phone.fixed(listed).then((isSent) => isSent || setSaid((said) => (said === now ? null : said)));
    if (next) way.swap({ is: "note", key: keyOf(next) });
    else way.back();
  }
  function onUndo({ listed }: JustSaid) {
    setSaid(null);
    setTab("check");
    const spot = { is: "note", key: keyOf(listed) } as const;
    if (way.opened.at(-1)?.is === "note") way.swap(spot);
    else open(spot);
    void phone.takeBack(listed);
  }

  const last = way.opened.at(-1);
  const before = way.opened.at(-2);
  const back = { to: before ? OPENED[before.is] : NAMES[way.place], onBack: way.back };
  const undoAt = (at: string) => (said?.at === at ? { said, onUndo: () => onUndo(said) } : undefined);

  function opened(spot: Spot) {
    switch (spot.is) {
      case "note": {
        const listed = notes.find((it) => keyOf(it) === spot.key);
        if (!listed) return <Gone what="note" />;
        // The ones beside it in its list, if that's where it was opened.
        const among = before ? [] : of(listed.note.status);
        return <NoteOnPhone key={spot.key} listed={listed} among={among} onTurn={(it) => way.swap({ is: "note", key: keyOf(it) })} phone={phone} onSaid={(isWrong) => goOn(listed, isWrong)} undo={undoAt(spot.key)} />;
      }
      case "plan": {
        const plan = plans.find((it) => planKey(it) === spot.key);
        return plan ? <PlanOnPhone key={spot.key} plan={plan} notes={notes} onNote={openNote} /> : <Gone what="test plan" />;
      }
      case "round": {
        const round = inRounds(plans.filter((it) => !it.archived)).find((it): it is Round => isRound(it) && it.key === spot.key);
        return round ? <RoundPage round={round} reads onPlan={openPlan} /> : <Gone what="round" />;
      }
      case "page": {
        const page = inUse.find((it) => pageKey(it) === spot.key);
        if (!page) return <Gone what="page" />;
        return <PageOnPhone key={spot.key} page={page} pages={inUse} notes={notes} cases={cases} onSeen={() => void phone.opened(page.project, page.name)} onNote={openNote} onCase={(it) => open({ is: "case", key: caseKey(it) })} />;
      }
      case "case": {
        const it = cases.find((it) => caseKey(it) === spot.key);
        return it ? <CaseOnPhone it={it} plans={plans} notes={notes} onPlan={openPlan} onNote={openNote} /> : <Gone what="test case" />;
      }
      case "phone":
        return <ThisPhone back={back} me={me} phone={phone} />;
      case "new-note":
        return (
          <NewNote
            project={project}
            name={names[project] ?? project}
            phone={phone}
            onSaved={() => {
              setTab("new");
              way.back();
            }}
          />
        );
    }
  }

  function place() {
    switch (way.place) {
      case "home":
        return (
          <HomeOnPhone
            look={look}
            check={check}
            fresh={of("new")}
            claude={of("claude").length}
            plans={plans}
            onChoose={phone.choose}
            onCheck={(first) => {
              setTab("check");
              way.go("notes", { is: "note", key: keyOf(first) });
            }}
            onNew={() => {
              setTab("new");
              way.go("notes");
            }}
            onPlan={(it) => way.go("plans", { is: "plan", key: planKey(it) })}
            onPhone={() => open({ is: "phone" })}
          />
        );
      case "notes":
        return <NotesOnPhone tab={tab} onTab={setTab} of={of} onOpen={openNote} onAdd={() => open({ is: "new-note" })} canAdd={project !== ""} undo={undoAt("")} />;
      case "plans":
        return <PlansOnPhone plans={plans} onPlan={openPlan} onRound={(it) => open({ is: "round", key: it.key })} />;
      case "wiki":
        return <WikiOnPhone pages={inUse} onPage={openPage} />;
      case "cases":
        return <CasesOnPhone cases={cases} pages={inUse} onCase={(it) => open({ is: "case", key: caseKey(it) })} />;
    }
  }

  const needs = { notes: check.length, plans: plans.filter(canTest).length, wiki: inUse.filter(isNews).length, cases: cases.filter((it) => !it.archived && it.state === "again").length };
  return (
    <Names value={names}>
      <Shared value={shared}>
        <WikiThere value={{ pages: inUse, onPage: openPage }}>
          <WayBack value={last ? back : null}>
            {phone.cutOff && (
              <p className="cut-off" role="status">
                No internet. What you see is from {phone.cutOff.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}.
              </p>
            )}
            {phone.problem && (
              <div className="problem" role="alert">
                <span>{phone.problem}</span>
                <button type="button" onClick={phone.onRead}>
                  OK
                </button>
              </div>
            )}
            {last ? opened(last) : place()}
            {!last && <Around at={way.place} needs={needs} onGo={(to) => way.go(to)} />}
          </WayBack>
        </WikiThere>
      </Shared>
    </Names>
  );
}
