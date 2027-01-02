import type { Section, Step } from "../planApi";

/** What only a button on the PC does. */
const ON_THE_PC = ["run", "there", "picture", "needs"];

/** How something goes, in words. Its commands and places are for the PC, where the app is. A step without words is left out. */
export const toRead = (parts: Section[]): Section[] => parts.map((part) => ({ ...part, steps: part.steps.map(inWords).filter((step) => step.title || step.text || step.parts.length > 0) }));

const inWords = (step: Step): Step => ({
  ...step,
  commands: [],
  parts: step.parts.filter((part) => !ON_THE_PC.includes(part.what)).map((part) => ({ ...part, commands: [] })),
});
