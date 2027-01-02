// What the settings ask about Dogear on an iPhone. The shapes match phones_page.rs and the cloud copy's phones.rs.
// An empty `at` is your own cloud copy, and another one is where somebody shares a project with you.
import { invoke } from "@tauri-apps/api/core";
import type { Person } from "./peopleApi";

export interface PhoneIn {
  number: number;
  /** Whose it is. The name is empty for your own, if you've never said what you're called. */
  person: Pick<Person, "number" | "name">;
  /** When it was let in, and when it was there last, in milliseconds. */
  made: number;
  last: number;
  /** It asks for Face ID. */
  locks: boolean;
  /** The names of the projects it sees. Null if that's all of them. */
  sees: string[] | null;
}

export interface Phones {
  phones: PhoneIn[];
  /** The code that nobody has used yet. */
  waits: { until: number; scanned: boolean } | null;
}

export interface ToScan {
  /** The rows of the picture, with a "#" for each dark square. */
  rows: string[];
  letters: string;
  until: number;
}

export const phones = (at: string) => invoke<Phones>("phones", { at });
export const phoneCode = (at: string) => invoke<ToScan>("phone_code", { at });
export const hidePhoneCode = (at: string) => invoke<void>("hide_phone_code", { at });
export const removePhone = (at: string, phone: number) => invoke<void>("remove_phone", { at, phone });
