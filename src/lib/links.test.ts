import { describe, expect, it } from "vitest";
import { bitsOf, blocksOf, plain } from "./links";

describe("what a page's text is made of", () => {
  it("has links with and without words of their own, code, and what matters", () => {
    expect(bitsOf("[[Ana|Ana]] sells `salt` in [[Old Street]], **always**")).toEqual([
      { is: "link", to: "ana", text: "Ana" },
      { is: "words", text: " sells " },
      { is: "code", text: "salt" },
      { is: "words", text: " in " },
      { is: "link", to: "old-street", text: "" },
      { is: "words", text: ", " },
      { is: "strong", text: "always" },
    ]);
  });

  it("leaves what only looks like one of them as it was written", () => {
    for (const text of ["It's 5` long", "[[]] and [[ ]]", "2 ** 3 ** 4", "[not a link]"]) expect(plain(text)).toBe(text);
    expect(bitsOf("`[[ana]]` is how you write it")[0]).toEqual({ is: "code", text: "[[ana]]" });
    expect(plain("See [the map](https://example.com/map) and [[wind-mill]]")).toBe("See the map and wind mill");
  });

  it("comes in sentences, lists, tables and smaller headings", () => {
    const text = "One line\nand its end\n\n- Salt\n  - From the sea\n\n- Fish that\n  swim\n1. First\n### By day\n| Who | When |\n|---|:-:|\n| Ana | noon |\n```\na  b\n```";
    expect(blocksOf(text)).toEqual([
      { is: "words", text: "One line\nand its end" },
      {
        is: "list",
        numbered: false,
        items: [
          { text: "Salt", deep: false },
          { text: "From the sea", deep: true },
          { text: "Fish that swim", deep: false },
        ],
      },
      { is: "list", numbered: true, items: [{ text: "First", deep: false }] },
      { is: "heading", text: "By day" },
      { is: "table", rows: [["Who", "When"], ["Ana", "noon"]] },
      { is: "code", text: "a  b" },
    ]);
  });
});
