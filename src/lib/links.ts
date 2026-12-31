// What a page of the wiki is made of: words, code, and links to other pages. wiki_links.rs finds the same links.

export type Bit = { is: "words" | "code" | "strong"; text: string } | { is: "link"; to: string; text: string };

/** A page's name as links have it: small letters, with a dash for a space. */
export const pageName = (said: string) => said.trim().toLowerCase().split(/\s+/).join("-");

/** The first is code, then a link with its words, something important, and the words of a link to a web page. */
const PIECES = /`([^`]+)`|\[\[([^\]|]*)(?:\|([^\]]*))?\]\]|\*\*(?=\S)(.+?)\*\*|\[([^\]]+)\]\(https?:[^)\s]+\)/g;

/** "[[ana|Ana]] sells `salt`" as a link, words and code. A link without words of its own has none, as the page's title says
 *  more than its name. A backtick without another one is only a backtick. */
export function bitsOf(text: string): Bit[] {
  const bits: Bit[] = [];
  let from = 0;
  const isCode = text.split("`").length % 2 === 1;
  for (const found of text.matchAll(PIECES)) {
    const [whole, code, to, words, strong, web] = found;
    if (found.index > from) bits.push({ is: "words", text: text.slice(from, found.index) });
    if (code !== undefined && isCode) bits.push({ is: "code", text: code });
    else if (strong !== undefined) bits.push({ is: "strong", text: strong });
    else if (to?.trim()) bits.push({ is: "link", to: pageName(to), text: words?.trim() ?? "" });
    else bits.push({ is: "words", text: web ?? whole });
    from = found.index + whole.length;
  }
  if (from < text.length) bits.push({ is: "words", text: text.slice(from) });
  return bits;
}

/** The same without its marks, to search in. */
export const plain = (text: string): string =>
  bitsOf(text)
    .map((bit) => (bit.is === "link" ? bit.text || bit.to.replaceAll("-", " ") : bit.is === "strong" ? plain(bit.text) : bit.text))
    .join("");

/** What's under a heading: sentences, a list, a smaller heading, a table, or lines to show as they are. */
export type Block =
  | { is: "words" | "heading" | "code"; text: string }
  | { is: "list"; numbered: boolean; items: { text: string; deep: boolean }[] }
  | { is: "table"; rows: string[][] };

const ITEM = /^(\s*)(?:[-*+]|(\d+)[.)])\s+(.*)$/;
const isRule = (row: string[]) => row.every((cell) => /^:?-+:?$/.test(cell));

/** The text of a section, in its blocks. A line that goes on under an item belongs to it. */
export function blocksOf(text: string): Block[] {
  const blocks: Block[] = [];
  let code: string[] | null = null;
  /** The next line begins something new. */
  let apart = true;
  for (const line of text.split(/\r?\n/)) {
    const last = apart ? undefined : blocks.at(-1);
    if (line.trim().startsWith("```")) {
      if (code) blocks.push({ is: "code", text: code.join("\n") });
      [code, apart] = [code ? null : [], true];
    } else if (code) code.push(line);
    else if (!line.trim()) apart = true;
    else {
      const [, space = "", number, item] = ITEM.exec(line) ?? [];
      const heading = /^#{3,6}\s+(.*)$/.exec(line)?.[1];
      const before = blocks.at(-1);
      if (heading !== undefined) blocks.push({ is: "heading", text: heading });
      else if (item !== undefined) {
        const one = { text: item, deep: space.length > 1 };
        // Empty lines can be between the items of one list.
        if (before?.is === "list" && (one.deep || before.numbered === !!number)) before.items.push(one);
        else blocks.push({ is: "list", numbered: !!number, items: [one] });
      } else if (line.trim().startsWith("|")) {
        const row = line.trim().replace(/^\||\|$/g, "").split("|").map((cell) => cell.trim());
        if (last?.is === "table") last.rows.push(...(isRule(row) ? [] : [row]));
        else blocks.push({ is: "table", rows: [row] });
      } else if (last?.is === "list") {
        const end = last.items.at(-1);
        if (end) end.text += ` ${line.trim()}`;
      } else if (last?.is === "words") last.text += `\n${line.trim()}`;
      else blocks.push({ is: "words", text: line.trim() });
      apart = heading !== undefined;
    }
  }
  if (code?.length) blocks.push({ is: "code", text: code.join("\n") });
  return blocks;
}
