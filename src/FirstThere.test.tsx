import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { note } from "./phone/testPhone";
import { Thumbnail } from "./Thumbnail";

vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (path: string) => path }));
afterEach(cleanup);

it("shows the next picture for one that can't be read, and nothing after the last", () => {
  const { container } = render(<Thumbnail listed={note("door", "The door is stuck", { thumbnail: "thumbnail.jpg", frames: ["frame-1.jpg", "frame-2.jpg"] })} />);
  const shown = () => container.querySelector("img")?.getAttribute("src")?.split("/").at(-1);
  const all = [];
  for (let name = shown(); name; name = shown()) {
    all.push(name);
    fireEvent.error(container.querySelector("img")!);
  }
  expect(all).toEqual(["thumbnail.jpg", "frame-2.jpg", "picture.png"]);
});
