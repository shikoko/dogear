import { convertFileSrc } from "@tauri-apps/api/core";
import type { Page } from "../wikiApi";

/** Where the window can load a page's picture from. */
export const pictureOf = ({ picturesIn }: Page, file: string) => convertFileSrc([picturesIn, file].join(picturesIn.includes("\\") ? "\\" : "/"));
