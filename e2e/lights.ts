// Looks whether the lights in a button's corners (pixels.css) leave its words and pictures clear.
import type { Locator } from "@playwright/test";

/** What the lights cover while the pointer is on it, and how much room there is left and right of what's in it. */
export async function underLights(button: Locator) {
  await button.hover();
  return button.evaluate((it) => {
    const own = it.getBoundingClientRect();
    const lights = getComputedStyle(it, "::after");
    const [x, y, wide, high] = [own.x + parseFloat(lights.left), own.y + parseFloat(lights.top), parseFloat(lights.width), parseFloat(lights.height)];
    const arm = parseFloat(getComputedStyle(it).getPropertyValue("--arm"));
    const inside: [string, DOMRect][] = [...it.querySelectorAll("img, svg")].map((picture) => [picture.nodeName, picture.getBoundingClientRect()]);
    const words = document.createTreeWalker(it, NodeFilter.SHOW_TEXT);
    while (words.nextNode()) {
      const range = document.createRange();
      range.selectNodeContents(words.currentNode);
      inside.push(...[...range.getClientRects()].map((box): [string, DOMRect] => [words.currentNode.textContent ?? "", box]));
    }
    // Each corner is a line of lights across and one down, and a light is 3 pixels.
    const across = [y, y + high - 3].flatMap((top) => [x, x + wide - arm].map((left) => new DOMRect(left, top, arm, 3)));
    const down = [y, y + high - arm].flatMap((top) => [x, x + wide - 3].map((left) => new DOMRect(left, top, 3, arm)));
    const meet = (one: DOMRect, other: DOMRect) => one.left < other.right && one.right > other.left && one.top < other.bottom && one.bottom > other.top;
    return {
      shows: lights.content !== "none",
      covers: inside.filter(([, box]) => [...across, ...down].some((line) => meet(line, box))).map(([what]) => what),
      left: Math.min(...inside.map(([, box]) => box.left)) - x,
      right: x + wide - Math.max(...inside.map(([, box]) => box.right)),
    };
  });
}
