import { type ReactNode, useEffect, useRef, useState } from "react";
import type { Listed } from "./api";
import { address } from "./lib/address";
import "./styles/wall.css";

/** How far apart the lights are, in pixels. */
const LIGHT = 8;

interface Props {
  /** The note with the picture. */
  listed: Listed;
  /** What to show if the picture can't be read. */
  instead: ReactNode;
}

/** A note's picture on a wall of lights, each light in the colour of that part of the picture. */
export function InLights({ listed, instead }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [state, setState] = useState<"dark" | "lit" | "failed">("dark");
  const from = address(listed, listed.note.picture);

  useEffect(() => {
    const lights = canvas.current;
    const wall = lights?.parentElement;
    if (!lights || !wall) return;
    const picture = new Image();
    const watching = new ResizeObserver(() => light(lights, wall, picture));
    let gone = false;
    picture.src = from;
    // A picture of a large screen takes a while to read, and the page doesn't wait for it.
    picture.decode().then(
      () => {
        if (gone) return;
        light(lights, wall, picture);
        watching.observe(wall);
        setState("lit");
      },
      () => gone || setState("failed"),
    );
    return () => {
      gone = true;
      watching.disconnect();
    };
  }, [from]);

  if (state === "failed") return instead;
  return (
    <div className={`wall in-lights ${state}`} aria-hidden="true">
      <canvas ref={canvas} />
    </div>
  );
}

/** Draws the middle of the picture over the whole wall, with one pixel for each light. The page makes them larger. */
function light(lights: HTMLCanvasElement, wall: HTMLElement, picture: HTMLImageElement) {
  const [across, down] = [Math.ceil(wall.clientWidth / LIGHT), Math.ceil(wall.clientHeight / LIGHT)];
  if (across === 0 || down === 0 || (lights.width === across && lights.height === down)) return;
  [lights.width, lights.height] = [across, down];
  [lights.style.width, lights.style.height] = [`${across * LIGHT}px`, `${down * LIGHT}px`];
  const on = lights.getContext("2d");
  if (!on) return;
  const scale = Math.min(picture.naturalWidth / across, picture.naturalHeight / down);
  const [width, height] = [across * scale, down * scale];
  on.imageSmoothingQuality = "high";
  on.drawImage(picture, (picture.naturalWidth - width) / 2, (picture.naturalHeight - height) / 2, width, height, 0, 0, across, down);
}
