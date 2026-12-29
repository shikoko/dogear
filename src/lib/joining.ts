import type { AppRule, Target } from "../api";

/** One window of each open app that isn't on the list. */
export const windowsOf = (open: Target[], apps: AppRule[]): Target[] =>
  open.filter(({ exe }, at) => !apps.some((it) => it.exe === exe) && open.findIndex((it) => it.exe === exe) === at);

/** Only the letters and digits: "Lantern Town" is in "lanterntown-win64.exe". */
const plain = (text: string) => text.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");

/** The app that a project of this name is most likely about. Empty if none is like it. */
export function appOf(name: string, apps: AppRule[], windows: Target[], nameOf: (project: string) => string): string {
  const wanted = plain(name);
  if (!wanted) return "";
  const has = (text: string) => plain(text).includes(wanted);
  const listed = apps.find((it) => plain(nameOf(it.project)) === wanted) ?? apps.find((it) => has(it.exe));
  return (listed ?? windows.find((it) => has(it.title) || has(it.exe)))?.exe ?? "";
}

/** What each of these apps is called in the list. Its program is there only if another one has the same name. */
export function labelled(all: { exe: string; name: string }[]): { exe: string; label: string }[] {
  const again = (name: string) => all.filter((it) => it.name === name).length > 1;
  return all.map(({ exe, name }) => ({ exe, label: again(name) ? `${name} (${exe})` : name }));
}
