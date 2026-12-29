import { useCallback, useEffect, useRef, useState } from "react";
import { frameFrom, middleOf, pictureAt } from "./lib/films";
import { useVolume } from "./useVolume";

export const SPEEDS = [1, 0.5, 0.25, 0.1] as const;

/** Two pictures further apart than this weren't one after the other. */
const APART = 0.25;

/**
 * Plays a film, or two versions of it together, and knows which picture is showing. The longer one says where they are,
 * and the shorter one waits for it at its end.
 */
export function useFilm(known: number) {
  const videos = useRef(new Set<HTMLVideoElement>());
  const [at, setAt] = useState(0);
  const [length, setLength] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [speed, setSpeed] = useState<number>(1);
  const [loops, setLoops] = useState(true);
  const volume = useVolume();
  const { heard } = volume;
  /** For a file that doesn't say how long a picture shows: what was seen while it played. */
  const [seen, setSeen] = useState(0);
  const frame = known || (seen && frameFrom(seen));
  /** The same for what happens later, outside of a drawing of the page. */
  const now = useRef({ at, speed, heard, playing, frame, wanted: null as number | null, sought: false });
  useEffect(() => {
    now.current.frame = frame;
  }, [frame]);
  useEffect(() => {
    now.current.speed = speed;
    for (const video of videos.current) video.playbackRate = speed;
  }, [speed]);
  useEffect(() => {
    now.current.heard = heard;
    for (const video of videos.current) video.volume = heard;
  }, [heard]);

  const isAt = useCallback((seconds: number) => {
    now.current.at = seconds;
    setAt(seconds);
  }, []);

  const ref = useCallback(
    (video: HTMLVideoElement | null) => {
      if (!video) return;
      const all = videos.current;
      all.add(video);
      const longest = () => [...all].every((it) => it === video || !(it.duration > video.duration));
      let last = -1;
      let asked = 0;
      const onPicture = (_: number, { mediaTime }: { mediaTime: number }) => {
        const since = mediaTime - last;
        if (!video.paused && last >= 0 && since > 0.001 && since < APART) setSeen((before) => (before && before <= since ? before : since));
        last = mediaTime;
        // On its way to a place you asked for, it can still show the one before.
        if (longest() && !now.current.sought) isAt(mediaTime);
        asked = video.requestVideoFrameCallback(onPicture);
      };
      const canTell = typeof (video as Partial<HTMLVideoElement>).requestVideoFrameCallback === "function";
      if (canTell) asked = video.requestVideoFrameCallback(onPicture);
      const onReady = () => {
        setLength(Math.max(...[...all].map((it) => (Number.isFinite(it.duration) ? it.duration : 0))));
        video.playbackRate = now.current.speed;
        video.volume = now.current.heard;
        // Another version starts where the one before it was.
        const { at, frame } = now.current;
        if (at > 0) video.currentTime = Math.min(middleOf(pictureAt(at, frame), frame), Math.max(0, video.duration - 0.001));
      };
      const onTime = () => !canTell && longest() && isAt(video.currentTime);
      video.addEventListener("loadedmetadata", onReady);
      video.addEventListener("durationchange", onReady);
      video.addEventListener("timeupdate", onTime);
      return () => {
        all.delete(video);
        if (canTell) video.cancelVideoFrameCallback(asked);
        video.removeEventListener("loadedmetadata", onReady);
        video.removeEventListener("durationchange", onReady);
        video.removeEventListener("timeupdate", onTime);
      };
    },
    [isAt],
  );

  function move(seconds: number) {
    // While it's still looking for a place, only the last one that was asked for counts.
    if ([...videos.current].some((it) => it.seeking)) {
      now.current.wanted = seconds;
      return;
    }
    now.current.wanted = null;
    for (const video of videos.current) video.currentTime = Math.min(seconds, Math.max(0, (video.duration || 0) - 0.001));
  }

  function pause() {
    now.current.playing = false;
    setPlaying(false);
    for (const video of videos.current) video.pause();
  }

  function start() {
    setPlaying(true);
    Object.assign(now.current, { playing: true, sought: false });
    // It's refused if the video goes away first.
    for (const video of videos.current) if (!video.ended) video.play().catch(() => {});
  }

  function play() {
    if ([...videos.current].every((it) => it.ended)) move(0);
    start();
  }

  /** To the picture that's showing at this time. */
  function seek(seconds: number) {
    pause();
    now.current.sought = true;
    // It goes there once it's loaded.
    if (!length) return isAt(seconds);
    const last = pictureAt(Math.max(0, length - 0.001), frame);
    const picture = Math.min(last, pictureAt(Math.min(seconds, length), frame));
    isAt(picture * (frame || 1 / 30));
    move(Math.min(middleOf(picture, frame), Math.max(0, length - 0.001)));
  }

  return {
    at,
    length,
    /** 0 as long as that isn't known. */
    frame,
    playing,
    speed,
    loops,
    volume,
    setSpeed,
    setLoops,
    play,
    pause,
    seek,
    toggle: () => (playing ? pause() : play()),
    /** One picture on, or back. */
    step: (by: 1 | -1) => seek(middleOf(pictureAt(now.current.at, frame) + by, frame)),
    props: {
      ref,
      onSeeked: () => {
        const { wanted } = now.current;
        if (wanted !== null) move(wanted);
      },
      onEnded: () => {
        // It also ends when you go to its last picture. And the shorter one waits for the longer one.
        if (!now.current.playing || ![...videos.current].every((it) => it.ended)) return;
        if (loops) play();
        else pause();
      },
    },
  };
}

export type Player = ReturnType<typeof useFilm>;
