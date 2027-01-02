import { AddPlan } from "./AddPlan";
import { Cases } from "./Cases";
import { FilmPage } from "./FilmPage";
import { FilmsPage } from "./FilmsPage";
import type { Going } from "./going";
import { Home } from "./Home";
import { bareOf, keyOf as caseKey } from "./lib/cases";
import { keyOf as filmKey, nextToSee } from "./lib/films";
import { keyOf } from "./lib/notes";
import { canTest, keyOf as planKey, nextPart } from "./lib/plans";
import type { Project } from "./lib/projects";
import { replacing, roundOf } from "./lib/rounds";
import { roundAt } from "./lib/trail";
import { keyOf as pageKey } from "./lib/wiki";
import { Notes } from "./Notes";
import { OneNote } from "./OneNote";
import type * as api from "./api";
import { LinksToPages } from "./PageChip";
import { PeoplePage } from "./PeoplePage";
import type { Plan } from "./planApi";
import { PlanPage } from "./PlanPage";
import { PlansPage } from "./PlansPage";
import { RoundPage } from "./RoundPage";
import { Statistics } from "./Statistics";
import { TestRunPage } from "./TestRunPage";
import type { CaseLook } from "./useCaseList";
import type { Notebook } from "./useNotebook";
import type { NoteList, NoteLook } from "./useNoteLook";
import type { PeopleNow } from "./usePeople";
import type { Spot } from "./usePlaces";
import { Wiki } from "./Wiki";
import { type WikiLook, WikiPage } from "./WikiPage";
import { YouAreIn } from "./YouAreIn";

interface Props extends Notebook {
  now: api.Overview;
  /** What has the page. */
  at: Spot;
  going: Going;
  /** To what it was opened from. */
  onBack: () => void;
  projects: Project[];
  /** The one it's all about. Undefined for all of them. */
  project: Project | undefined;
  people: PeopleNow;
  list: NoteList;
  look: NoteLook;
  onCopy: (notes: api.Listed[]) => void;
  wikiLook: WikiLook;
  onWikiLook: (look: WikiLook) => void;
  caseLook: CaseLook;
  onCaseLook: (next: Partial<CaseLook>) => void;
  /** To the settings of the cloud copy. */
  onCloud: () => void;
  /** A plan was added to another project. */
  onProject: (folder: string) => void;
}

/** What has the page beside the menu: a place, or something that was opened. */
export function OnPage({ at, going, project, people, ...its }: Props) {
  const { now, notes, plans, films, pages, cases, fixed, change, list, look, onCopy, wikiLook, onWikiLook } = its;
  const { running, settings } = now;
  const ofChosen = <Of extends { project: string }>(all: Of[]) => all.filter((it) => !project || it.project === project.folder);
  const shared = people.now.projects.find((it) => it.project === project?.folder);
  const onPlan = (it: Plan, step?: string) => void going.goOn(it, step);
  const common = { notes, plans, running, change, onPlan, onNote: going.note };

  switch (at.is) {
    case "home":
      return (
        <Home
          notes={ofChosen(notes)}
          plans={ofChosen(plans)}
          fixed={ofChosen(fixed)}
          settings={settings}
          copied={look.copied}
          onCopy={onCopy}
          onCheck={going.check}
          onNew={going.newNotes}
          onPlan={onPlan}
          film={nextToSee(undefined, ofChosen(films), notes)}
          onFilm={going.film}
          shared={shared}
        />
      );
    case "joined":
      return project ? (
        <YouAreIn
          name={project.name}
          shared={shared}
          plans={ofChosen(plans)}
          app={settings.apps.find((it) => it.project === project.folder)}
          onPlans={() => going.place("plans")}
          onPlan={onPlan}
        />
      ) : null;
    case "notes":
      return (
        <Notes
          notes={ofChosen(notes)}
          list={list}
          look={look}
          mixed={!project}
          before={ofChosen(fixed).length > 0}
          settings={settings}
          change={change}
          onCopy={onCopy}
          onOpen={(it) => going.noteAmong(look.tab, it)}
        />
      );
    case "note":
      return (
        <OneNote
          at={at.key}
          among={at.among}
          notes={notes}
          list={list}
          look={look}
          plans={plans}
          films={films}
          cases={cases}
          running={running}
          change={change}
          onSwap={(key) => going.nextNote(at.among, key)}
          onFilm={going.filmOf}
          onBack={its.onBack}
        />
      );
    case "plans":
      return <PlansPage plans={ofChosen(plans)} mixed={!project} onPlan={onPlan} onRound={going.round} onAdd={going.addPlan} />;
    case "add":
      return (
        <AddPlan
          projects={its.projects.map((it) => it.folder)}
          current={project?.folder ?? null}
          change={change}
          onAdded={(added) => {
            if (project && project.folder !== added.project) its.onProject(added.project);
            going.plan(added);
          }}
        />
      );
    case "round": {
      const round = roundAt(at.key, plans);
      return round ? <RoundPage round={round} onPlan={onPlan} /> : null;
    }
    case "plan": {
      const plan = plans.find((it) => planKey(it) === at.key);
      if (!plan) return null;
      const ofProject = plans.filter((it) => it.project === plan.project);
      const inUse = ofProject.filter((it) => !it.archived);
      const toTest = ofChosen(plans).filter((it) => it !== plan && canTest(it));
      const next = nextPart(plan, inUse) ?? toTest.find((it) => it.project === plan.project) ?? toTest[0];
      return (
        <LinksToPages key={at.key} project={plan.project}>
          <PlanPage
            {...common}
            plan={plan}
            others={inUse.filter((it) => it !== plan)}
            newer={plan.archived ? replacing(plan, ofProject) : []}
            round={plan.archived ? undefined : roundOf(plan, inUse)}
            onRound={going.round}
            onRunPage={() => going.run(plan)}
            next={next}
            onNext={() => (next ? onPlan(next) : going.place("home"))}
          />
        </LinksToPages>
      );
    }
    case "run": {
      const plan = plans.find((it) => planKey(it) === at.key);
      return plan ? <TestRunPage key={at.key} plan={plan} running={running} change={change} onStep={(step) => onPlan(plan, step.key)} /> : null;
    }
    case "films":
      return <FilmsPage films={ofChosen(films)} notes={notes} mixed={!project} onFilm={going.film} />;
    case "film": {
      const film = films.find((it) => filmKey(it) === at.key);
      const next = nextToSee(film, ofChosen(films), notes);
      if (!film) return null;
      return (
        <FilmPage
          key={`${at.key} ${at.from}`}
          film={film}
          notes={notes}
          next={next}
          onNext={() => next && going.nextFilm(next)}
          from={notes.find((it) => keyOf(it) === at.from)}
          change={change}
          onNote={going.note}
        />
      );
    }
    case "wiki": {
      const wiki = ofChosen(pages);
      const mixed = !project && new Set(wiki.map((it) => it.project)).size > 1;
      return <WikiPage pages={wiki} bare={bareOf(wiki, ofChosen(cases))} mixed={mixed} look={wikiLook} onLook={onWikiLook} onOpen={going.page} />;
    }
    case "page": {
      const page = pages.find((it) => pageKey(it) === at.key);
      return page ? <Wiki {...common} key={at.key} page={page} pages={pages} cases={cases} onOpen={going.page} onCase={going.testCase} /> : null;
    }
    case "cases":
    case "case":
      return (
        <Cases
          {...common}
          cases={at.is === "case" ? cases : ofChosen(cases)}
          pages={at.is === "case" ? pages : ofChosen(pages)}
          one={at.is === "case" ? cases.find((it) => caseKey(it) === at.key) : undefined}
          onOpen={going.testCase}
          onRun={going.run}
          onBare={() => {
            onWikiLook({ only: "bare", said: "" });
            going.place("wiki");
          }}
          look={its.caseLook}
          onLook={its.onCaseLook}
        />
      );
    case "people":
      return project ? <PeoplePage key={project.folder} {...people} project={project.folder} name={project.name} onSetUp={its.onCloud} /> : null;
    case "statistics":
      return <Statistics fixed={ofChosen(fixed)} notes={notes} onNote={going.note} />;
  }
}
