import { useState } from "react";
import { AddPlan } from "./AddPlan";
import * as api from "./api";
import { Arrange } from "./Arrange";
import { Cases } from "./Cases";
import { Checking } from "./Checking";
import { type Copied, CopyNew } from "./CopyNew";
import { FilmPage } from "./FilmPage";
import { Home } from "./Home";
import { Invitation } from "./Invitation";
import { Known } from "./Known";
import { copyText } from "./lib/clipboard";
import { keyOf as caseKey } from "./lib/cases";
import { fitting, type Group, grouped, groupsBy, stillThere } from "./lib/arrange";
import { fieldsOf } from "./lib/facts";
import { filmOf, keyOf as filmKey, nextToSee } from "./lib/films";
import { wordsOf } from "./lib/caseWords";
import { partsOf } from "./lib/labels";
import { testedIn } from "./lib/locks";
import { type Filter, forClaude, keyOf, shown } from "./lib/notes";
import { canTest, keyOf as planKey, nextPart } from "./lib/plans";
import { projectsOf, suggestedName } from "./lib/projects";
import { replacing, type Round, roundOf } from "./lib/rounds";
import { isNews, keyOf as pageKey } from "./lib/wiki";
import { NoneFit, NoNotes } from "./NoNotes";
import { NoteList } from "./NoteList";
import { OpenNote } from "./OpenNote";
import { LinksToPages } from "./PageChip";
import { notNow, seenOut } from "./peopleApi";
import { PeoplePage } from "./PeoplePage";
import { goToStep, type Plan } from "./planApi";
import { PlanPage } from "./PlanPage";
import { ProjectSwitch } from "./ProjectSwitch";
import { RoundPage } from "./RoundPage";
import { Settings, type SettingsPage } from "./Settings";
import { type Overall, Sidebar } from "./Sidebar";
import { Statistics } from "./Statistics";
import { TopBar } from "./TopBar";
import { useArranged } from "./useArranged";
import { useCaseLook } from "./useCaseList";
import { useNotebook } from "./useNotebook";
import { usePeople } from "./usePeople";
import { useProject } from "./useProject";
import { Wiki } from "./Wiki";
import type { Only } from "./WikiList";
import { YouAreIn } from "./YouAreIn";
import "./styles/notebook.css";

type Page = Overall | "notes" | "settings" | "plan" | "round" | "film" | "wiki" | "cases" | "joined";

/** The notebook window: Home, the notes, a plan or a round of them, the statistics or the settings, beside the sidebar. */
export function Notebook() {
  const { now, notes, plans, films, pages, cases, fixed, problem, uncounted, change } = useNotebook();
  const people = usePeople();
  const { invitation } = people;
  const [page, setShowing] = useState<Page | null>(null);
  /** Where the settings were opened from. */
  const [before, setBefore] = useState<Page>("home");
  const [firstSettings, setFirstSettings] = useState<SettingsPage | undefined>();
  const [status, setStatus] = useState<api.Status | null>(null);
  const [picked, setPicked] = useState("");
  /** The notes answered in this round of checking. */
  const [done, setDone] = useState<string[]>([]);
  const [copied, setCopied] = useState<Copied | null>(null);
  /** The plan that's showing, or one in the round that is. A new one if it has no project. */
  const [planned, setPlanned] = useState({ project: "", name: "" });
  /** The key of the film that's showing, and of the note you came from. */
  const [seen, setSeen] = useState({ film: "", from: "" });
  /** The key of the page of the wiki that's open. */
  const [read, setRead] = useState("");
  const [onlyPages, setOnlyPages] = useState<Only | null>(null);
  /** The key of the test case that's open. */
  const [testCase, setTestCase] = useState("");
  const [look, onLook] = useCaseLook();
  const projects = now && notes && plans ? projectsOf(now.settings, notes, plans, [...people.now.projects, ...pages]) : [];
  const [project, chooseProject] = useProject(projects);
  const arranged = useArranged();

  if (!now || !notes || !plans) return null;
  // The first thing to do is to add an app.
  const first = now.settings.apps.length === 0 && notes.length === 0 && !project ? "settings" : "home";
  const film = films.find((it) => filmKey(it) === seen.film);
  // A film can be deleted while it's showing.
  const asked = page === "film" && !film ? first : (page ?? first);
  // The people are always one project's.
  const chosen = asked === "people" && !project ? "home" : asked;
  const showing = invitation ? "invitation" : chosen;
  // "You're in" is in the place of a new project's Home.
  const there = showing === "joined" ? "home" : showing;
  const overall = there === "home" || there === "statistics" || there === "people" ? there : null;
  const shared = people.now.projects.find((it) => it.project === project?.folder);
  /** How many you are. Alone you aren't any. */
  const together = shared && shared.members.length > 1 ? shared.members.length : 0;
  const filter: Filter = { status, project: project?.folder ?? null };
  const ofChosen = <Of extends { project: string }>(all: Of[]) => all.filter((it) => !project || it.project === project.folder);
  const here = shown(notes, filter);
  const fields = fieldsOf(ofChosen(notes));
  const wanted = stillThere(arranged.wanted, fields, ofChosen(notes));
  const by = groupsBy(arranged.by, fields, here);
  const groups = grouped(fitting(here, wanted, fields), by, arranged.sort);
  const listed = groups.flatMap((group) => group.notes);
  const fresh = shown(notes, { ...filter, status: "new" }).filter((it) => !it.unreadable);
  const open = listed.find((note) => keyOf(note) === picked) ?? listed[0];
  const checking = showing === "notes" && status === "check";
  const ofProject = plans.filter((it) => it.project === planned.project);
  const plan = ofProject.find((it) => it.name === planned.name) ?? ofProject[0];
  /** Without the archive. */
  const inUse = ofProject.filter((it) => !it.archived);
  const toTest = ofChosen(plans).filter((it) => it !== plan && canTest(it));
  const nextPlan = plan && (nextPart(plan, inUse) ?? toTest.find((it) => it.project === plan.project) ?? toTest[0]);
  const round = plan && !plan.archived ? roundOf(plan, inUse) : undefined;
  const showsRound = showing === "round" && !!round;
  // The last plan of a round can be deleted while it's showing.
  const showsPlan = showing === "plan" || (showing === "round" && !round);
  const planOn = showsPlan || showsRound ? (plan ? planKey(plan) : "") : null;
  const nextFilm = nextToSee(film, ofChosen(films), notes);
  const wiki = ofChosen(pages);
  const problems = [problem, uncounted, now.settingsProblem, now.shortcutProblem, now.recordingProblem].filter(Boolean);

  /** An invitation that you go away from is put away. Its link still works. */
  function setPage(page: Page) {
    if (invitation) void people.ask(notNow());
    setShowing(page);
  }

  /** Copies first: a note that says it's with Claude must have been given to it. */
  async function copyAll(together: api.Listed[]) {
    const give = async () => {
      for (const note of together) await api.givenToClaude(note);
    };
    const worked = await change(copyText(forClaude(together)).then(give));
    setCopied(worked ? { count: together.length, project: together[0]?.project ?? "" } : null);
  }
  const copyNew = (from: api.Listed[]) => (
    <CopyNew notes={from} copied={copied} onCopy={(together) => void copyAll(together)} />
  );

  function showPlan(project: string, name: string, page: "plan" | "round" = "plan") {
    setPlanned({ project, name });
    setPage(page);
  }

  function showRound({ plans: [first] }: Round) {
    if (first) showPlan(first.project, first.name, "round");
  }

  /** Opens the plan. It's the one you're testing from then on, so the small box over the app shows it too. */
  async function goOn(plan: Plan, step?: string) {
    const went = change(goToStep(plan, step ?? (plan.begun ? plan.on : "")));
    // The page starts at the step the plan is on.
    if (!step || (await went)) showPlan(plan.project, plan.name);
  }

  function showFilm(film: string, from = "") {
    setSeen({ film, from });
    setPage("film");
  }

  /** At a page, by its key, or before you choose one. */
  function openWiki(key: string) {
    setRead(key);
    setPage("wiki");
  }

  /** At a test case, by its key, or at all of them. */
  function openCase(key: string) {
    setTestCase(key);
    setPage("cases");
  }

  function openOverall(page: Overall) {
    setCopied(null);
    setPage(page);
  }

  /** Opens the settings, or goes back to where you were. */
  function toggleSettings(first?: SettingsPage) {
    if (showing === "settings") return setPage(before);
    if (chosen !== "settings") setBefore(chosen);
    setFirstSettings(first);
    setPage("settings");
  }

  function openNote(note: api.Listed) {
    show(null);
    setPicked(keyOf(note));
  }

  /** A part belongs to its project, so it changes there. */
  async function rename({ part = "", notes }: Group, name: string) {
    for (const folder of new Set(notes.map((it) => it.project))) {
      if (!(await change(api.renamePart(folder, part, name)))) return false;
    }
    return true;
  }

  function show(next: api.Status | null) {
    // The round is over once you leave with nothing left to check.
    if (checking && next !== "check" && listed.length === 0) setDone([]);
    setStatus(next);
    setCopied(null);
    setPage("notes");
  }

  return (
    <Known names={now.settings.names} shared={people.now.projects} pages={pages} onPage={(it) => openWiki(pageKey(it))}>
      <TopBar
        now={now}
        onPause={(paused) => void change(api.setPaused(paused))}
        settings={showing === "settings"}
        onSettings={() => toggleSettings()}
        onUpdate={() => void change(api.restartToUpdate())}
      />
      {problems.map((words) => (
        <p className="problem" role="alert" key={words}>
          {words}
        </p>
      ))}
      {people.now.out.length > 0 && (
        <div className="problem is-news" role="status">
          You aren&apos;t in {people.now.out.join(" or ")} any more. What was here is in the Recycle Bin.
          <button type="button" className="quiet" onClick={() => void people.ask(seenOut())}>
            OK
          </button>
        </div>
      )}
      <div className="notebook">
        {showing === "settings" ? (
          <Settings now={now} change={change} onBack={() => toggleSettings()} people={people} first={firstSettings} />
        ) : (
          <Sidebar
            overall={overall}
            people={project ? together : null}
            onOverall={openOverall}
            wiki={wiki.length > 0 ? wiki.filter((it) => !it.archived && isNews(it)).length : null}
            wikiOn={showing === "wiki"}
            onWiki={() => openWiki(showing === "wiki" ? "" : read)}
            cases={ofChosen(cases)}
            casesOn={showing === "cases"}
            onCases={() => openCase(showing === "cases" ? "" : testCase)}
            notes={ofChosen(notes)}
            status={showing === "notes" ? status : undefined}
            onStatus={show}
            plans={ofChosen(plans)}
            planOn={planOn}
            onPlan={(it) => void goOn(it)}
            onRound={showRound}
            onAddPlan={() => showPlan("", "")}
            films={ofChosen(films)}
            filmOn={showing === "film" ? seen.film : null}
            onFilm={(it) => showFilm(filmKey(it))}
          >
            {projects.length > 0 && (
              <ProjectSwitch
                projects={projects}
                project={project}
                onChoose={(folder) => {
                  // Another project has its own parts.
                  arranged.onWanted({});
                  // Home, the statistics and the wiki are about any project.
                  if (!overall && showing !== "wiki") show(null);
                  chooseProject(folder);
                }}
                suggested={project ? suggestedName(project, notes) : ""}
                onName={(name) => change(api.nameProject(project?.folder ?? "", name))}
              />
            )}
          </Sidebar>
        )}
        {showing === "home" && (
          <Home
            notes={ofChosen(notes)}
            plans={ofChosen(plans)}
            fixed={ofChosen(fixed)}
            settings={now.settings}
            copied={copied}
            onCopy={(together) => void copyAll(together)}
            onStatus={show}
            onPlan={(it, step) => void goOn(it, step)}
            onAddPlan={() => showPlan("", "")}
            film={nextToSee(undefined, ofChosen(films), notes)}
            onFilm={(it) => showFilm(filmKey(it))}
            onStatistics={() => openOverall("statistics")}
            shared={shared}
          />
        )}
        {showing === "people" && project && (
          <PeoplePage key={project.folder} {...people} project={project.folder} name={project.name} onSetUp={() => toggleSettings("cloud")} />
        )}
        {showing === "invitation" && invitation && (
          <Invitation
            {...people}
            invitation={invitation}
            called={people.now.called}
            apps={now.settings.apps}
            onIn={(folder, fresh) => {
              chooseProject(folder);
              setShowing(fresh ? "joined" : "home");
            }}
          />
        )}
        {showing === "joined" && project && (
          <YouAreIn
            name={project.name}
            shared={shared}
            plans={ofChosen(plans)}
            app={now.settings.apps.find((it) => it.project === project.folder)}
            onHome={() => openOverall("home")}
            onPlan={(it) => void goOn(it)}
          />
        )}
        {showing === "statistics" && <Statistics fixed={ofChosen(fixed)} notes={notes} onNote={openNote} />}
        {showsRound && <RoundPage round={round} onPlan={(it, step) => void goOn(it, step)} />}
        {showsPlan && plan && (
          <LinksToPages key={planKey(plan)} project={plan.project}>
            <PlanPage
              plan={plan}
              others={inUse.filter((it) => it !== plan)}
              newer={plan.archived ? replacing(plan, ofProject) : []}
              round={round}
              onRound={showRound}
              next={nextPlan}
              onNext={() => (nextPlan ? void goOn(nextPlan) : openOverall("home"))}
              notes={notes}
              running={now.running}
              change={change}
              onPlan={(it) => void goOn(it)}
              onNote={openNote}
            />
          </LinksToPages>
        )}
        {showsPlan && !plan && (
          <AddPlan
            projects={projects.map((it) => it.folder)}
            current={project?.folder ?? null}
            change={change}
            onAdded={(added) => {
              if (project && project.folder !== added.project) chooseProject(added.project);
              showPlan(added.project, added.name);
            }}
          />
        )}
        {showing === "wiki" && (
          <Wiki
            pages={wiki}
            open={read}
            only={onlyPages}
            onOnly={setOnlyPages}
            cases={ofChosen(cases)}
            onCase={(it) => openCase(caseKey(it))}
            mixed={!project}
            running={now.running}
            change={change}
            onOpen={setRead}
            notes={notes}
            plans={plans}
            onNote={openNote}
            onPlan={(it) => void goOn(it)}
          />
        )}
        {showing === "cases" && (
          <Cases
            cases={ofChosen(cases)}
            pages={wiki}
            open={testCase}
            onOpen={setTestCase}
            onBare={() => {
              setOnlyPages("bare");
              openWiki("");
            }}
            look={look}
            onLook={onLook}
            running={now.running}
            change={change}
            notes={notes}
            plans={plans}
            onPlan={(it) => void goOn(it)}
            onNote={openNote}
          />
        )}
        {showing === "film" && film && (
          <FilmPage
            key={`${filmKey(film)} ${seen.from}`}
            film={film}
            notes={notes}
            next={nextFilm}
            onNext={() => nextFilm && showFilm(filmKey(nextFilm))}
            from={notes.find((it) => keyOf(it) === seen.from)}
            change={change}
            onNote={openNote}
          />
        )}
        {checking && (
          <Checking
            key={filter.project}
            notes={ofChosen(notes)}
            plans={plans}
            done={done}
            onDone={setDone}
            change={change}
            running={now.running}
            onBack={() => show(null)}
            onClaude={() => show("claude")}
          />
        )}
        {showing === "notes" && !checking && here.length > 0 && (
          <>
            <NoteList
              groups={groups}
              open={open ? keyOf(open) : ""}
              mixed={!project}
              onRename={rename}
              onOpen={(note) => {
                setPicked(keyOf(note));
                setCopied(null);
              }}
            >
              <Arrange notes={here} fields={fields} by={by} arranged={arranged} wanted={wanted} />
              {copyNew(listed)}
            </NoteList>
            {open ? (
              <OpenNote
                key={keyOf(open)}
                listed={open}
                testing={testedIn(plans, open)}
                parts={wordsOf(cases.filter((it) => it.project === open.project), partsOf(notes.filter((it) => it.project === open.project))).part}
                change={change}
                running={now.running}
                onFilm={films.some((it) => filmKey(it) === filmOf(open)) ? () => showFilm(filmOf(open), keyOf(open)) : undefined}
              />
            ) : (
              <NoneFit onAll={() => arranged.onWanted({})} />
            )}
          </>
        )}
        {showing === "notes" && status !== "check" && here.length === 0 && (
          <NoNotes
            status={status}
            settings={now.settings}
            copied={copied}
            mixed={!project}
            before={ofChosen(fixed).length > 0}
            copyNew={fresh.length > 0 && copyNew(fresh)}
          />
        )}
      </div>
    </Known>
  );
}
