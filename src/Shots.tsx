import { convertFileSrc } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { By } from "./By";
import { ImageDots, PartDots, RunningDots, StepDots } from "./dots";
import { BinIcon } from "./icons";
import type { Picture, Plan, Step } from "./planApi";
import { deletePicture } from "./planApi";
import { type Numbers, TAKE } from "./useNumbers";
import { Words } from "./Words";
import "./styles/pixel-button.css";
import "./styles/shots.css";

/** The first of its files that can be read. In a shared project it can be on its way still, and then there's nothing. With
 *  `shows`, the page scrolls to it. */
function Shot({ files, alt, shows = false }: { files: string[]; alt: string; shows?: boolean }) {
  const [failed, setFailed] = useState<string[]>([]);
  const file = files.find((it) => !failed.includes(it));
  if (!file) return null;
  return (
    <img
      src={convertFileSrc(file)}
      alt={alt}
      decoding="async"
      onLoad={shows ? ({ currentTarget }) => currentTarget.scrollIntoView({ block: "nearest" }) : undefined}
      onError={() => setFailed([...failed, file])}
    />
  );
}

/** In the small box, beside what they were taken after. */
export const SmallShots = ({ pictures }: { pictures: Picture[] }) =>
  pictures.map(({ name, small, file }) => (
    <span className="small-shot" key={name}>
      <Shot files={[small, file]} alt="A picture you took" />
    </span>
  ));

/** The ones from before you did anything have a line of their own there. */
export function ShotRow({ pictures }: { pictures: Picture[] }) {
  const row = useRef<HTMLDivElement>(null);
  const count = useRef(pictures.length);
  useEffect(() => {
    // The box may have scrolled past it.
    if (pictures.length > count.current) row.current?.scrollIntoView({ block: "nearest" });
    count.current = pictures.length;
  }, [pictures.length]);
  if (pictures.length === 0) return null;
  return (
    <div className="part shot-row" ref={row}>
      <PartDots kind="picture" small />
      <div>
        <SmallShots pictures={pictures} />
      </div>
    </div>
  );
}

/** In the notebook, in the line of a step that asks for a picture. */
export function TakeButton({ number, numbers }: { number: number; numbers: Numbers }) {
  const went = numbers.went(number);
  const isP = numbers.toTake === number && !went;
  return (
    <div className="places">
      <button
        type="button"
        className={went === "worked" ? "pixel there is-worked" : "pixel there"}
        title="Take a picture of the app and keep it at this step"
        aria-label={went ? TAKE[went] : "Take picture"}
        aria-keyshortcuts={isP ? "P" : undefined}
        aria-busy={went === "running"}
        onClick={() => numbers.press(number)}
      >
        {went === "running" ? <RunningDots /> : went === "worked" ? <StepDots kind="done" /> : <ImageDots size={18 / 7} />}
        <span className="caps">Take picture</span>
        {isP && <kbd aria-hidden="true">P</kbd>}
      </button>
    </div>
  );
}

interface Props {
  plan: Plan;
  step: Step;
  /** Undefined if they aren't yours to change. */
  change: ((asked: Promise<void>) => Promise<boolean>) | undefined;
}

/** In the notebook, side by side, to compare them. A click makes one as large as there's room for. */
export function YourShots({ plan, step, change }: Props) {
  const [large, setLarge] = useState("");
  const pictures = plan.pictures[step.key] ?? [];
  if (pictures.length === 0) return null;
  const one = pictures.length === 1;
  return (
    <li>
      <PartDots kind="picture" />
      <h2>
        <span className="caps">{plan.shared ? (one ? "A picture from here" : "Pictures from here") : one ? "Your picture" : "Your pictures"}</span>
      </h2>
      <div className="shots">
        {pictures.map(({ name, small, file, words, did, by }) => {
          const isLarge = large === name;
          return (
            <figure className={isLarge ? "is-large" : undefined} key={name}>
              <button type="button" title={isLarge ? "Show it small" : "Show it large"} aria-expanded={isLarge} onClick={() => setLarge(isLarge ? "" : name)}>
                <Shot key={String(isLarge)} files={isLarge ? [file, small] : [small, file]} alt={words || did || "A picture of the app"} shows={isLarge} />
              </button>
              <figcaption>
                <span>{words ? <Words text={words} /> : did && <code>{did}</code>}</span>
                <By project={plan.project} by={by} />
                {isLarge && change && (
                  <button type="button" className="quiet" title="Move to the Recycle Bin" aria-label="Move to the Recycle Bin" onClick={() => void change(deletePicture(plan, name))}>
                    <BinIcon />
                  </button>
                )}
              </figcaption>
            </figure>
          );
        })}
      </div>
    </li>
  );
}
