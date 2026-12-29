import type { PeopleNow } from "../usePeople";

const nobody: PeopleNow = {
  now: { called: "", canShare: false, projects: [], out: [] },
  invitation: null,
  problem: "",
  ask: async () => true,
};

/** For the tests of pages that nobody else is on: vi.mock("./usePeople"). */
export const usePeople = () => nobody;
