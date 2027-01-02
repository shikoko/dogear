import { useState } from "react";
import * as api from "./api";
import { goingFrom } from "./going";
import { Invitation } from "./Invitation";
import { Known } from "./Known";
import { firstTab, needsOf, placesOf } from "./lib/menu";
import { copyText } from "./lib/clipboard";
import { forClaude } from "./lib/notes";
import { projectsOf, suggestedName } from "./lib/projects";
import { calledNow } from "./lib/trail";
import { OnPage } from "./OnPage";
import { notNow, seenOut } from "./peopleApi";
import { ProjectSwitch } from "./ProjectSwitch";
import { Settings, type SettingsPage } from "./Settings";
import { StoryAside } from "./StoryAside";
import { nameOfPlace, Sidebar } from "./Sidebar";
import { TopBar } from "./TopBar";
import { WayBack } from "./useBack";
import { useCaseLook } from "./useCaseList";
import { useNotebook } from "./useNotebook";
import { noteList, useNoteLook } from "./useNoteLook";
import { usePeople } from "./usePeople";
import { type Place, usePlaces } from "./usePlaces";
import { useProject } from "./useProject";
import { scrollToTop } from "./useScroll";
import type { WikiLook } from "./WikiPage";
import "./styles/notebook.css";

const EVERY_PAGE: WikiLook = { only: null, said: "" };

/** The notebook window: the menu, and beside it a place or what you opened there. The settings have a menu of their own. */
export function Notebook() {
  const { now, notes, plans, problem, uncounted, ...all } = useNotebook();
  const people = usePeople();
  const { invitation } = people;
  const places = usePlaces();
  /** The page of the settings to open first. Null while they're closed, and undefined until you've chosen anything. */
  const [settings, setSettings] = useState<{ first?: SettingsPage | undefined } | null | undefined>();
  const look = useNoteLook();
  const [wikiLook, setWikiLook] = useState(EVERY_PAGE);
  const [caseLook, onCaseLook] = useCaseLook();
  /** How many times the small box had gone on to another plan, when that was last looked at. */
  const [followed, setFollowed] = useState<number>();
  const { change, films, pages, cases } = all;
  const projects = now && notes && plans ? projectsOf(now.settings, notes, plans, [...people.now.projects, ...pages]) : [];
  const [project, chooseProject] = useProject(projects);

  if (!now || !notes || !plans) return null;
  // The first thing to do is to add an app.
  const setting = settings === undefined ? (now.settings.apps.length === 0 && notes.length === 0 && !project ? {} : null) : settings;
  const everything = { notes, plans, films, pages, cases, checked: look.done.length > 0 };
  const of = (folder: string | undefined) => {
    const its = <Of extends { project: string }>(all: Of[]) => all.filter((it) => folder === undefined || it.project === folder);
    return { notes: its(notes), plans: its(plans), films: its(films), pages: its(pages), cases: its(cases), isOne: folder !== undefined };
  };
  const here = of(project?.folder);
  const list = noteList(here.notes, look);

  const { opened } = places;
  const there = placesOf(here);
  // The last film of a project can be deleted while you look at it.
  const start = places.start === "joined" || there.includes(places.start) ? places.start : "home";
  const place = start === "joined" ? "home" : start;
  const spots = opened.flatMap((spot, at) => {
    const name = calledNow(spot, everything);
    return name === undefined ? [] : [{ spot, name, keep: at + 1 }];
  });
  const at = spots.at(-1)?.spot ?? { is: start };
  const before = spots.at(-2);
  const onBack = () => places.back(before?.keep ?? 0);
  const back = spots.length > 0 ? { to: before?.name ?? nameOfPlace(place), is: before?.spot.is, onBack } : null;
  const going = goingFrom({ places, at, plans, look, change });
  const { inBox } = now;
  const times = inBox?.times ?? 0;
  if (followed !== times) {
    setFollowed(times);
    const its = followed === undefined ? undefined : plans.find((it) => it.project === inBox?.project && it.name === inBox.plan);
    if (its && going.along(its) && project && project.folder !== its.project) chooseProject(its.project);
  }
  // The round is over once you leave with nothing left to check.
  if (look.done.length > 0 && list.of("check").length === 0 && !opened.some((it) => it.is === "note" && it.among === "check")) look.setDone([]);
  const problems = [problem, uncounted, now.settingsProblem, now.shortcutProblem, now.recordingProblem].filter(Boolean);

  /** Copies first: a note that says it's with Claude must have been given to it. */
  async function copyAll(together: api.Listed[]) {
    const give = async () => {
      for (const note of together) await api.givenToClaude(note);
    };
    const worked = await change(copyText(forClaude(together)).then(give));
    look.setCopied(worked ? { count: together.length, project: together[0]?.project ?? "" } : null);
  }

  /** An invitation that you go away from is put away. Its link still works. */
  function putAway() {
    if (invitation) void people.ask(notNow());
  }

  function go(to: Place, its = here) {
    putAway();
    look.setCopied(null);
    if (to === "notes") look.onTab(firstTab(its.notes, look.tab));
    places.go(placesOf(its).includes(to) ? to : "home");
  }

  function choose(folder: string | null) {
    // Another project has its own parts and lists.
    look.onEverything();
    setWikiLook(EVERY_PAGE);
    scrollToTop();
    chooseProject(folder);
    go(place, of(folder ?? undefined));
  }

  function openSettings(first?: SettingsPage) {
    putAway();
    setSettings({ first });
  }

  return (
    <Known names={now.settings.names} shared={people.now.projects} pages={pages} onPage={going.page}>
      <TopBar
        now={now}
        onPause={(paused) => void change(api.setPaused(paused))}
        settings={!!setting && !invitation}
        onSettings={() => (setting && !invitation ? setSettings(null) : openSettings())}
        onUpdate={() => void change(api.restartToUpdate())}
      />
      {problems.map((words) => (
        <p className="problem" role="alert" key={words}>
          {words}
        </p>
      ))}
      {now.storiesAside?.map((aside) => (
        <StoryAside key={aside.project} aside={aside} change={change} />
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
        {setting && !invitation ? (
          <Settings now={now} change={change} onBack={() => setSettings(null)} people={people} first={setting.first} />
        ) : (
          <>
            <Sidebar at={invitation ? null : place} places={there} needs={needsOf(here, notes)} onGo={go}>
              {projects.length > 0 && (
                <ProjectSwitch
                  projects={projects}
                  project={project}
                  onChoose={choose}
                  suggested={project ? suggestedName(project, notes) : ""}
                  onName={(name) => change(api.nameProject(project?.folder ?? "", name))}
                />
              )}
            </Sidebar>
            <div className="on-page">
              {invitation ? (
                <Invitation
                  {...people}
                  invitation={invitation}
                  called={people.now.called}
                  apps={now.settings.apps}
                  onIn={(folder, fresh) => {
                    chooseProject(folder);
                    setSettings(null);
                    places.go(fresh ? "joined" : "home");
                  }}
                />
              ) : (
                <WayBack value={back}>
                  <OnPage
                    {...all}
                    {...{ now, notes, plans, problem, uncounted, at, going, onBack, projects, project, people, list, look, wikiLook, caseLook, onCaseLook }}
                    onCopy={(together) => void copyAll(together)}
                    onWikiLook={setWikiLook}
                    onCloud={() => openSettings("cloud")}
                    onProject={chooseProject}
                  />
                </WayBack>
              )}
            </div>
          </>
        )}
      </div>
    </Known>
  );
}
