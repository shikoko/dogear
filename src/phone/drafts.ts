// What you've typed and not sent yet. It's the only thing of yours that stays on the iPhone, as it closes an app that you
// leave for a moment, and then your words would be gone. It goes as soon as they're sent, and when the iPhone is out.
const BEGINS = "typed ";

/** For a new note it's the project, and for what's still wrong the note. */
export const draft = (of: string) => localStorage.getItem(BEGINS + of) ?? "";

export function keepDraft(of: string, text: string) {
  if (text.trim()) localStorage.setItem(BEGINS + of, text);
  else localStorage.removeItem(BEGINS + of);
}

export function forgetDrafts() {
  for (const name of Object.keys(localStorage)) if (name.startsWith(BEGINS)) localStorage.removeItem(name);
}
