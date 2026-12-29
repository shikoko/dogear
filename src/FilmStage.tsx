import { useRef, useState } from "react";
import { DrawOn, type Shape } from "./DrawOn";
import type { Film } from "./filmApi";
import { filmAddress } from "./lib/films";
import type { Mark, Size } from "./lib/marks";
import type { Player } from "./useFilm";

interface Props {
  film: Film;
  /** The versions that show, by their numbers. The last one is the one you chose. */
  versions: number[];
  player: Player;
  marksOn: (version: number) => Mark[];
  shape: Shape;
  /** The version you're making a note about, or 0. Then a click doesn't play. */
  writing: number;
  /** The video a note's picture comes from. */
  onVideo: (number: number, video: HTMLVideoElement) => void;
  onDrawn: (mark: Mark, number: number) => void;
}

/** The film, as large as there's room for. With two versions they're side by side. */
export function FilmStage({ film, versions, ...rest }: Props) {
  return (
    <div className={versions.length > 1 ? "film-stage two" : "film-stage"}>
      {versions.map((number, index) => (
        <OneVersion key={number} film={film} number={number} named={versions.length > 1} main={index === versions.length - 1} {...rest} />
      ))}
    </div>
  );
}

type OneProps = Omit<Props, "versions"> & { number: number; named: boolean; main: boolean };

function OneVersion({ film, number, named, main, player, marksOn, shape, writing, onVideo, onDrawn }: OneProps) {
  const [size, setSize] = useState<Size>([16, 9]);
  const [failed, setFailed] = useState(false);
  /** It was playing when the pointer went down, so a click only stops it. */
  const wasPlaying = useRef(false);
  const version = film.versions[number - 1];
  if (!version) return null;
  const { ref, ...events } = player.props;
  return (
    <div className="film-side" inert={writing > 0 && writing !== number}>
      <DrawOn
        size={size}
        marks={marksOn(number)}
        shape={shape}
        onDown={() => {
          wasPlaying.current = player.playing;
          player.pause();
        }}
        onClick={() => !writing && !wasPlaying.current && player.play()}
        onDrawn={(mark) => onDrawn(mark, number)}
      >
        <video
          src={filmAddress(film, version)}
          ref={ref}
          // Or its picture couldn't be kept for a note.
          crossOrigin="anonymous"
          aria-label={`${film.title}, version ${number}`}
          muted={!main}
          playsInline
          preload="auto"
          onLoadedMetadata={(event) => {
            const { videoWidth, videoHeight } = event.currentTarget;
            if (videoWidth && videoHeight) setSize([videoWidth, videoHeight]);
            onVideo(number, event.currentTarget);
          }}
          onError={() => setFailed(true)}
          {...events}
        />
      </DrawOn>
      {named && (
        <span className="corner">
          <em className={main ? "newer" : undefined}>
            <span className="caps">Version {number}</span>
          </em>
        </span>
      )}
      {failed && <p role="alert">This film can&apos;t be played here. It&apos;s {version.file} in the film&apos;s folder.</p>}
    </div>
  );
}
