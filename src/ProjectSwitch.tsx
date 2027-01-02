import { type FocusEvent, useState } from "react";
import { ChooseDots, EyeDots, PencilDots } from "./dots";
import type { Project } from "./lib/projects";
import { Naming } from "./Naming";
import "./styles/pixel-button.css";
import "./styles/project-switch.css";

interface Props {
  projects: Project[];
  /** The one that's showing. Undefined for all of them. */
  project: Project | undefined;
  /** By its folder. Null for all of them. */
  onChoose: (folder: string | null) => void;
  /** What its name could be. */
  suggested?: string;
  /** True if it worked. Without it there's one project at a time and only its name to choose, as on an iPhone. */
  onName?: (name: string) => Promise<boolean>;
}

/** Which project the notebook is about. It opens the others to choose from, and a way to name this one. */
export function ProjectSwitch({ projects, project, onChoose, suggested = "", onName }: Props) {
  const [open, setOpen] = useState(false);
  const [naming, setNaming] = useState(false);
  const several = projects.length > 1;

  function choose(folder: string | null) {
    setOpen(false);
    onChoose(folder);
  }

  function onLeave(event: FocusEvent<HTMLElement>) {
    if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false);
  }

  if (naming && project && onName) {
    return (
      <div className="project-switch" key={project.folder}>
        <Naming what="The project's name" name={suggested} longest={60} onName={onName} onEnd={() => setNaming(false)} />
      </div>
    );
  }

  const title = !onName ? "Choose a project" : several ? "Choose a project, or name this one" : "Name this project";
  return (
    <div className="project-switch" onBlur={onLeave} onKeyDown={(event) => event.key === "Escape" && setOpen(false)}>
      <button type="button" className="pixel" title={title} aria-expanded={open} onClick={() => setOpen(!open)}>
        <b>{project?.name ?? "All projects"}</b>
        <ChooseDots />
      </button>
      {open && (
        <div className="menu">
          {several && (
            <>
              {projects.map((it) => (
                <button type="button" key={it.folder} aria-pressed={it === project} onClick={() => choose(it.folder)}>
                  <b title={it.name}>{it.name}</b>
                  {it.check > 0 && (
                    <span className="to-check" title="To check">
                      <EyeDots /> {it.check}
                    </span>
                  )}
                </button>
              ))}
              {onName && (
                <button type="button" aria-pressed={!project} onClick={() => choose(null)}>
                  <b>All projects</b>
                </button>
              )}
            </>
          )}
          {project && onName && (
            <button
              type="button"
              className="to-name"
              onClick={() => {
                setOpen(false);
                setNaming(true);
              }}
            >
              <PencilDots /> <b>Name this project</b>
            </button>
          )}
        </div>
      )}
    </div>
  );
}
