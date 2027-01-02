import { useEffect, useRef } from "react";
import { StepDots } from "./dots";
import { says, tells } from "./lib/there";
import { RunDots } from "./RunState";
import { SmallShots } from "./Shots";
import { type Numbers, SAID, TAKE, THERE } from "./useNumbers";
import "./styles/box-run.css";

/** The commands and places of a step in the small box, and the pictures to take. The first nine have a number each, and 0 is
 *  on the next one of the others. */
export const BoxCommands = ({ commands, from, numbers }: { commands: string[]; from: number; numbers: Numbers }) =>
  commands.length > 0 && (
    <div className={commands.length > 3 ? "commands many" : "commands"}>
      {commands.map((text, index) => (
        <BoxCommand key={index} text={text} number={from + index} numbers={numbers} />
      ))}
    </div>
  );

function BoxCommand({ text, number, numbers }: { text: string; number: number; numbers: Numbers }) {
  const [runs, went, way, takes] = [numbers.runs(number), numbers.went(number), numbers.way(number), numbers.isPicture(number)];
  // What it said is beside it, and can be wrong.
  const isCompared = numbers.check(number)?.said !== undefined;
  const key = number <= 9 ? number : number === numbers.more ? 0 : undefined;
  const pictures = numbers.shots(number);
  // Where a place is says nothing to you.
  const name = way ? says(way) : takes ? "Take picture" : "";
  const words = name || text;
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    // Its number works from further down too, and then you see how it goes, with the next one under it.
    if (went) void button.current?.scrollIntoView({ block: "center" });
  }, [went, pictures.length]);
  return (
    <>
      <button
        type="button"
        ref={button}
        className={["command", words.length < 18 && "short", runs && "runs", went && `is-${went}`].filter(Boolean).join(" ")}
        title={way ? tells(way) : takes ? "Take a picture of the app and keep it at this step" : runs ? `Run ${text} in the app` : `Copy ${text}`}
        aria-label={went && (way ? `${number} ${THERE[went](way)}` : takes ? `${number} ${TAKE[went]}` : SAID[went](text))}
        aria-busy={went === "running"}
        onClick={() => numbers.press(number)}
      >
        {key !== undefined && <kbd>{key}</kbd>} {name ? <span className="caps">{name}</span> : <code>{text}</code>}
        {(went === "running" || (went === "worked" && !isCompared)) && <RunDots state={went} small />}
        {went === "copied" && (
          <>
            <StepDots kind="done" small /> <span className="took">Copied</span>
          </>
        )}
      </button>
      <SmallShots pictures={pictures} />
    </>
  );
}
