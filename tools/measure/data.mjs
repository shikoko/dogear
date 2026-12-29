// Makes a folder of notes as large as a real one: 46 plans of a round, and 75 notes.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const pad = (n) => String(n).padStart(2, "0");
export function makeNotes(root) {
  const ids = [];
  for (let n = 0; n < 75; n++) {
    const at = new Date(Date.UTC(2026, 11, 20 + (n % 8), 10, n % 60, 5));
    const id = `2026-12-${20 + (n % 8)} 10${pad(n % 60)}05 something-is-wrong-${n}`;
    const folder = join(root, "Game", id);
    mkdirSync(join(folder, "frames"), { recursive: true });
    const isFixed = n < 58;
    const note = { text: `Something is wrong with thing number ${n} in the square`, status: isFixed ? "check" : "claude", at: at.toISOString(), app: "powershell.exe", window: "Game", fix: isFixed ? "Moved it somewhere else" : "", frames: [], picture: "" };
    writeFileSync(join(folder, "note.json"), JSON.stringify(note, null, 2));
    writeFileSync(join(folder, "note.md"), note.text);
    ids.push(id);
  }
  mkdirSync(join(root, "Game", "plans"), { recursive: true });
  for (let p = 0; p < 46; p++) {
    let text = `# The thing number ${p}\nBranch: feature/thing-${p}\nVersion: 0.4.12\nRound: The big build\nOrder: ${p + 1}\n\nLook at the things that are new in this one.\n\n## Try it\n`;
    for (let s = 0; s < 10; s++) {
      text += `- Look at part ${s} of thing ${p} [id: s${s}]\n`;
      if (s % 2) text += `  Do: Go to the place\n  There: \`go ${s} ${p} 12\`\n  Do: Make it day: \`day 14:30\`\n  See: The thing is where it belongs, and nobody walks into it on the way to the bakery\n  See: It has a shadow\n`;
    }
    text += "\n## Your notes\n";
    for (let s = 0; s < 3; s++) text += `- The thing is out of the way ${s} [id: n${s}] [note: ${ids[(p * 3 + s) % 58]}]\n`;
    writeFileSync(join(root, "Game", "plans", `thing-${pad(p)}.md`), text);
  }
  writeFileSync(join(root, "settings.json"), JSON.stringify({ seconds: 10, autoUpdate: false, apps: [{ exe: "powershell.exe", project: "Game" }] }));
}
