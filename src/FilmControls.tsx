import { BackOneDots, LoopDots, OnDots, PauseDots, PlayDots } from "./dots";
import { clock, pictureAt } from "./lib/films";
import { Switch } from "./Switch";
import { type Player, SPEEDS } from "./useFilm";

const NAMES: Record<(typeof SPEEDS)[number], string> = { 1: "1×", 0.5: "½×", 0.25: "¼×", 0.1: "⅒×" };

/** Playing, one picture at a time, how fast, over and over, and where it is. */
export function FilmControls({ player }: { player: Player }) {
  const { at, length, frame, playing, speed, loops } = player;
  const all = frame ? Math.round(length / frame) : 0;
  return (
    <div className="film-controls">
      <button type="button" aria-label={playing ? "Pause" : "Play"} title={`${playing ? "Pause" : "Play"} (Space)`} onClick={player.toggle}>
        {playing ? <PauseDots /> : <PlayDots />}
      </button>
      <span className="arrows">
        <button type="button" aria-label="One frame back" title="One frame back (←)" onClick={() => player.step(-1)}>
          <BackOneDots />
        </button>
        <button type="button" aria-label="One frame on" title="One frame on (→)" onClick={() => player.step(1)}>
          <OnDots />
        </button>
      </span>
      <Switch
        label="How fast it plays"
        choices={SPEEDS.map((is) => ({ is: is as number, name: NAMES[is] }))}
        chosen={speed}
        onChoose={player.setSpeed}
      />
      <button type="button" aria-pressed={loops} aria-label="Play it over and over" title="Play it over and over (L)" onClick={() => player.setLoops(!loops)}>
        <LoopDots />
      </button>
      <output>
        <b>{clock(at)}</b>
        {all > 0 && (
          <span>
            frame {Math.min(all, pictureAt(at, frame) + 1)} of {all}
          </span>
        )}
      </output>
    </div>
  );
}
