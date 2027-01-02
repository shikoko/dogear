import type { Status } from "./api";
import type { Kind } from "./lib/labels";
import { NAME } from "./lib/wordmark";
import type { SettingsPage } from "./Settings";

// Pictures made of little lights, as in Mathom. In a row, # is lit, + is lit in yellow, o is half lit, . is off, and a
// space is nothing. What's lit has to be in the middle of its rows: it stands beside words.

interface Props {
  rows: string[];
  /** How wide one light and the gap after it are, in pixels. */
  size: number;
  className?: string;
  /** What it says, if it isn't only decoration. */
  label?: string;
}

const LIT: Record<string, string> = { "#": "lit", "+": "lit yellow", o: "lit half", ".": "off" };

export function Dots({ rows, size, className = "", label }: Props) {
  const width = rows[0]?.length ?? 0;
  return (
    <svg
      className={`dots ${className}`}
      width={width * size}
      height={rows.length * size}
      viewBox={`0 0 ${width * 3} ${rows.length * 3}`}
      {...(label ? { role: "img", "aria-label": label } : { "aria-hidden": true })}
    >
      {rows.flatMap((row, y) =>
        [...row].map(
          (light, x) =>
            LIT[light] && (
              <rect key={`${x},${y}`} className={LIT[light]} x={x * 3 + 0.3} y={y * 3 + 0.3} width="2.4" height="2.4" rx="0.5" />
            ),
        ),
      )}
    </svg>
  );
}

const STATUS: Record<Status, string[]> = {
  // A spark, a turning ring, an eye and a tick.
  new: ["...#...", "...#...", "..###..", "#######", "..###..", "...#...", "...#..."],
  claude: ["..####.", ".....##", "o.....#", "o.....#", "o.....#", "oo...##", ".ooooo."],
  check: [".......", "..###..", ".#...#.", "#..#..#", ".#...#.", "..###..", "......."],
  fixed: ["......#", ".....##", "....##.", "#...#..", "##.##..", ".###...", "..#...."],
};

/** Without its unlit lights, a picture is right among words or on something light. */
const litOnly = (rows: string[]) => rows.map((row) => row.replaceAll(".", " "));

export const StatusDots = ({ status, small = false }: { status: Status; small?: boolean }) =>
  small ? (
    <Dots rows={litOnly(STATUS[status])} size={13 / 7} className={`status-${status}`} />
  ) : (
    <Dots rows={STATUS[status]} size={18 / 7} className={`status-${status}`} />
  );

const HOURGLASS = ["#######", ".#...#.", "..###..", "...#...", "..#.#..", ".#.#.#.", "#######"];

/** What a note is about: paint, going on, a cogwheel, an hourglass, lightning, a speaker, a letter and a bulb. */
const KIND: Record<Kind, string[]> = {
  look: ["...#...", "..###..", "..###..", ".#####.", ".#####.", ".#####.", "..###.."],
  movement: ["#..#...", ".#..#..", "..#..#.", "...#..#", "..#..#.", ".#..#..", "#..#..."],
  behaviour: ["..#.#..", ".#####.", "##...##", ".#...#.", "##...##", ".#####.", "..#.#.."],
  speed: HOURGLASS,
  crash: ["...##..", "..##...", ".#####.", "...##..", "..##...", ".##....", ".#....."],
  sound: ["...#...", "..##.#.", "####..#", "####..#", "####..#", "..##.#.", "...#..."],
  text: ["#######", "#..#..#", "...#...", "...#...", "...#...", "...#...", "..###.."],
  idea: ["..###..", ".#...#.", ".#...#.", ".#...#.", "..###..", ".......", "..###.."],
};

export const KindDots = ({ kind, small = false }: { kind: Kind; small?: boolean }) => (
  <Dots rows={small ? litOnly(KIND[kind]) : KIND[kind]} size={(small ? 13 : 18) / 7} className="kind" />
);

export const FunnelDots = () => (
  <Dots rows={["       ", "#######", " ##### ", "  ###  ", "   #   ", "   #   ", "       "]} size={13 / 7} />
);

export const SortDots = () => (
  <Dots rows={["#######", "       ", "#####  ", "       ", "###    ", "       ", "#      "]} size={13 / 7} />
);

/** On something chosen, to let go of it. */
export const LetGoDots = () => <Dots rows={["#   #", " # # ", "  #  ", " # # ", "#   #"]} size={9 / 5} className="let-go" />;

/** Where a step of a test plan stands: not yet, done, wrong, a point to stop at, or a question. */
export const STEP_LIGHTS = {
  open: [".......", ".......", ".......", ".......", ".......", ".......", "......."],
  done: STATUS.fixed,
  wrong: ["#.....#", "##...##", ".##.##.", "..###..", ".##.##.", "##...##", "#.....#"],
  skipped: [".......", ".......", ".......", ".#####.", ".......", ".......", "......."],
  stop: ["..###..", ".#####.", "##...##", "##...##", "##...##", ".#####.", "..###.."],
  ask: [".#####.", "##...##", ".....##", "...###.", "...#...", ".......", "...#..."],
  again: ["..####.", ".#....#", "#......", "#...###", "#....##", ".#..#.#", "..##..."],
};

export const StepDots = ({ kind, small = false }: { kind: keyof typeof STEP_LIGHTS; small?: boolean }) =>
  small ? (
    <Dots rows={STEP_LIGHTS[kind].map((row) => row.replaceAll(".", " "))} size={13 / 7} />
  ) : (
    <Dots rows={STEP_LIGHTS[kind]} size={18 / 7} />
  );

/**
 * The parts of a step: an arrow for something to do, a command line's sign if it has a command, a pin for a place, a pointer
 * for the menu, an exclamation mark for what has to be so first, an hourglass for the wait, an eye for what you should see, an equals sign for what Dogear compares, a pencil for what it writes down, and a
 * ring for what's done several times. Then a branch and a letter for a commit, and a fork for a
 * question that decides what comes next.
 */
const GO = [".......", "...#...", "...##..", "######.", "...##..", "...#...", "......."];
const PENCIL = [".....##", "....###", "...###.", "..###..", ".###...", "###....", "##....."];
/** Over and over. */
const LOOP = ["..###.#", ".#...##", "#...###", "#......", "#.....#", ".#...#.", "..###.."];
/** A place on a map. */
const PLACE = ["..###..", ".#####.", ".##.##.", ".#####.", "..###..", "...#...", "...#..."];
const PART = {
  do: GO,
  there: PLACE,
  needs: ["..###..", "..###..", "..###..", "...#...", ".......", "..###..", "..###.."],
  picture: ["#######", "#.....#", "#...#.#", "#.#...#", "####..#", "#######", "#######"],
  run: ["#......", ".#.....", "..#....", "...#...", "..#....", ".#.....", "#...###"],
  menu: [".#.....", ".##....", ".###...", ".####..", ".#####.", ".#.##..", "....##."],
  wait: HOURGLASS,
  see: STATUS.check,
  check: [".......", "#######", "#######", ".......", "#######", "#######", "......."],
  write: PENCIL,
  until: HOURGLASS,
  repeat: LOOP,
  commit: ["##...##", "##...##", ".#...#.", ".#..##.", ".####..", "##.....", "##....."],
  files: GO,
  message: ["#######", "#.....#", "#######", "#.....#", "#.....#", "#######", ".#....."],
  asks: ["...#...", "...#...", "..###..", ".##.##.", "##...##", "#.....#", "#.....#"],
};

/** For what isn't ready yet, too. */
export const WAIT_LIGHTS = PART.wait;

export const PartDots = ({ kind, small = false }: { kind: keyof typeof PART; small?: boolean }) =>
  small ? (
    <Dots rows={litOnly(PART[kind])} size={13 / 7} className={`part-${kind}`} />
  ) : (
    <Dots rows={PART[kind]} size={18 / 7} className={`part-${kind}`} />
  );

/** Between two menus. */
export const ThenDots = () => <Dots rows={["#  ", " # ", "  #", " # ", "#  "]} size={13 / 7} className="then" />;

export const PLAN_LIGHTS = ["#.#####", ".......", "#.#####", ".......", "#.###..", ".......", "#.#####"];

export const PlanDots = ({ small = false }: { small?: boolean }) => <Dots rows={small ? litOnly(PLAN_LIGHTS) : PLAN_LIGHTS} size={(small ? 13 : 18) / 7} />;

/** What's tested again and again: a tick that stays. */
const CASES = ["......#", ".....##", "#...##.", "##.##..", ".###...", ".......", "#######"];

export const CasesDots = ({ small = false }: { small?: boolean }) => <Dots rows={small ? litOnly(CASES) : CASES} size={(small ? 13 : 18) / 7} />;

/** The tick without its unlit lights, which would be a dark square on a coloured button. */
export const TickDots = () => <Dots rows={litOnly(STATUS.fixed)} size={18 / 7} />;

export const CrossDots = () => (
  <Dots rows={["#     #", "##   ##", " ## ## ", "  ###  ", " ## ## ", "##   ##", "#     #"]} size={18 / 7} />
);

export const CopyDots = ({ small = false }: { small?: boolean }) => (
  <Dots
    rows={["#####  ", "#      ", "# #####", "# #   #", "# #   #", "  #   #", "  #####"]}
    size={small ? 13 / 7 : 18 / 7}
  />
);

export const ImageDots = ({ label, size = 13 / 7 }: { label?: string; size?: number }) => (
  <Dots
    rows={["#######", "#     #", "#   # #", "# #   #", "####  #", "#######", "#######"]}
    size={size}
    className="image"
    {...(label && { label })}
  />
);

/** A frame that isn't filled in yet. */
export const PreviewDots = () => (
  <Dots rows={["## # ##", "#     #", "       ", "#     #", "       ", "#     #", "## # ##"]} size={13 / 7} />
);

export const VideoDots = ({ size = 13 / 7, label }: { size?: number; label?: string }) => (
  <Dots
    rows={["#     ", "###   ", "##### ", "######", "##### ", "###   ", "#     "]}
    size={size}
    className="video"
    {...(label && { label })}
  />
);

/** There are others to choose from. */
export const ChooseDots = () => (
  <Dots rows={["   #   ", "  # #  ", " #   # ", "       ", " #   # ", "  # #  ", "   #   "]} size={13 / 7} />
);

/** Something to check, small enough for a row that has a name and a number. */
export const EyeDots = () => <StatusDots status="check" small />;

export const PencilDots = () => <Dots rows={litOnly(PENCIL)} size={13 / 7} className="pencil" />;

/** Your voice, to talk instead of typing. */
export const MicDots = () => (
  <Dots rows={["  ###  ", "  ###  ", "# ### #", "# ### #", " #   # ", "  ###  ", "   #   "]} size={13 / 7} />
);

export const CircleDots = () => (
  <Dots rows={["  ###  ", " #   # ", "#     #", "#     #", "#     #", " #   # ", "  ###  "]} size={13 / 7} />
);

export const ThereDots = () => <Dots rows={PLACE.map((row) => row.replaceAll(".", " "))} size={18 / 7} />;

/** Starts a command. */
export const PlayDots = () => <Dots rows={["#     ", "###   ", "##### ", "######", "##### ", "###   ", "#     "]} size={13 / 7} />;

export const StopDots = () => <Dots rows={["#####", "#####", "#####", "#####", "#####"]} size={13 / 7} />;

/** A command is running. It turns (run.css). */
export const RunningDots = ({ small = false }: { small?: boolean }) =>
  small ? (
    <Dots rows={STATUS.claude.map((row) => row.replaceAll(".", " "))} size={13 / 7} className="turning" />
  ) : (
    <Dots rows={STATUS.claude} size={18 / 7} className="turning" />
  );

export const FolderDots = () => (
  <Dots rows={["###    ", "#  ####", "#     #", "#     #", "#     #", "#######"]} size={13 / 7} className="folder" />
);

export const WarningDots = () => (
  <Dots rows={["   #   ", "  ###  ", "  # #  ", " ## ## ", " ## ## ", "#######", "### ###"]} size={13 / 7} />
);

/** What's behind it is seldom needed. */
/** Lines under one another: a list of all of it. */
export const ListDots = () => <Dots rows={litOnly(PLAN_LIGHTS)} size={13 / 7} />;

export const MoreDots = () => <Dots rows={["## ## ##", "## ## ##"]} size={13 / 7} />;

export const UpDots = () => <Dots rows={["   #   ", "  ###  ", " ## ## ", "##   ##"]} size={13 / 7} />;

export const DownDots = () => <Dots rows={["##   ##", " ## ## ", "  ###  ", "   #   "]} size={13 / 7} />;

export const ArrowDots = () => (
  <Dots rows={["   #   ", "    #  ", "     # ", "#######", "     # ", "    #  ", "   #   "]} size={13 / 7} />
);

export const BackDots = () => (
  <Dots rows={["   #   ", "  #    ", " #     ", "#######", " #     ", "  #    ", "   #   "]} size={13 / 7} />
);

/** For a plan that somebody else is on. */
export const LOCK_LIGHTS = ["..###..", ".#...#.", ".#...#.", "#######", "###.###", "###.###", "#######"];

export const LockDots = ({ small = false }: { small?: boolean }) => (
  <Dots rows={small ? litOnly(LOCK_LIGHTS) : LOCK_LIGHTS} size={(small ? 13 : 18) / 7} />
);

/** Two people. */
const PEOPLE = [".##....", ".##.##.", "....##.", "####...", "####.##", "####.##", "####.##"];

/** The pages of the settings: a window, a pencil, a plug, a cloud, an iPhone, the people, and something that comes down. */
const SETTINGS: Record<SettingsPage, string[]> = {
  apps: ["#######", "#.....#", "#######", "#.....#", "#.....#", "#.....#", "#######"],
  noting: PENCIL,
  ai: ["..#.#..", "..#.#..", ".#####.", ".#####.", "..###..", "...#...", "...#..."],
  cloud: [".......", "..###..", ".####..", "######.", "#######", ".#####.", "......."],
  phones: [".#####.", ".#...#.", ".#...#.", ".#...#.", ".#...#.", ".##.##.", ".#####."],
  people: PEOPLE,
  updates: ["...#...", "...#...", ".#####.", "..###..", "...#...", ".......", "#######"],
};

export const SettingsDots = ({ page }: { page: SettingsPage }) => <Dots rows={SETTINGS[page]} size={18 / 7} />;

export const PeopleDots = () => <Dots rows={PEOPLE} size={18 / 7} />;

/** Where Dogear opens. */
export const HomeDots = () => (
  <Dots rows={["...#...", "..###..", ".#####.", "#######", ".##.##.", ".##.##.", ".##.##."]} size={18 / 7} />
);

export const BarsDots = () => (
  <Dots rows={["......#", "......#", "...#..#", "...#..#", "#..#..#", "#..#..#", "#..#..#"]} size={18 / 7} />
);

const BOOK = ["##...##", "#.#.#.#", "#..#..#", "#..#..#", "#..#..#", "##.#.##", "..###.."];

/** An open book, for the wiki. */
export const BookDots = ({ small = false }: { small?: boolean }) => <Dots rows={small ? litOnly(BOOK) : BOOK} size={(small ? 13 : 18) / 7} />;

/** A looking glass, to find a page. */
export const FindDots = () => (
  <Dots rows={[" ###   ", "#   #  ", "#   #  ", "#   #  ", " ####  ", "    ## ", "     ##"]} size={13 / 7} />
);

/** A piece of film, for the ones that Claude sends. */
export const FilmDots = () => (
  <Dots rows={["#.#.#.#", "#######", "#.....#", "#.....#", "#.....#", "#######", "#.#.#.#"]} size={18 / 7} />
);

export const PauseDots = () => <Dots rows={["## ##", "## ##", "## ##", "## ##", "## ##", "## ##", "## ##"]} size={13 / 7} />;

const ON = ["#   ##", "##  ##", "### ##", "######", "### ##", "##  ##", "#   ##"];

/** One picture of the film on, and one back. */
export const OnDots = () => <Dots rows={ON} size={13 / 7} />;
export const BackOneDots = () => <Dots rows={ON.map((row) => [...row].reverse().join(""))} size={13 / 7} />;

export const SoundDots = () => (
  <Dots rows={["   #   ", "  ## # ", "####  #", "####  #", "####  #", "  ## # ", "   #   "]} size={13 / 7} />
);

export const NoSoundDots = () => (
  <Dots rows={["   #    ", "  ##    ", "#### # #", "####  # ", "#### # #", "  ##    ", "   #    "]} size={13 / 7} />
);

export const LoopDots = () => <Dots rows={litOnly(LOOP)} size={13 / 7} />;

const DIGITS: Record<string, string> = {
  "0": ".###. #...# #...# #...# #...# #...# .###.",
  "1": "..#.. .##.. ..#.. ..#.. ..#.. ..#.. .###.",
  "2": ".###. #...# ....# ..##. .#... #.... #####",
  "3": "####. ....# ....# .###. ....# ....# ####.",
  "4": "#...# #...# #...# ##### ....# ....# ....#",
  "5": "##### #.... ####. ....# ....# #...# .###.",
  "6": ".###. #.... #.... ####. #...# #...# .###.",
  "7": "##### ....# ...#. ..#.. ..#.. ..#.. ..#..",
  "8": ".###. #...# #...# .###. #...# #...# .###.",
  "9": ".###. #...# #...# .#### ....# ....# .###.",
  "%": "##..# ##..# ...#. ..#.. .#... #..## #..##",
  "-": "..... ..... ..... .###. ..... ..... .....",
};

/** A number, or a percentage, large. */
export function NumberDots({ text, size }: { text: string; size: number }) {
  const each = [...text].map((digit) => (DIGITS[digit] ?? "").split(" "));
  const rows = Array.from({ length: 7 }, (_, row) => each.map((digit) => digit[row]).join("."));
  return <Dots rows={rows} size={size} className="number" label={text} />;
}

/** Dogear's name, with the folded corner after it. `lit` is how much of it is lit from the left, from 0 to 1. */
export function Wordmark({ size = 2.9, lit = 1 }: { size?: number; lit?: number }) {
  const rows = NAME.map((row) => {
    const until = Math.round(row.length * lit);
    return row.slice(0, until) + ".".repeat(row.length - until);
  });
  return <Dots rows={rows} size={size} className="wordmark" label="Dogear" />;
}
