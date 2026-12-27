import { expect, it } from "vitest";
import { Refused, unlessRefused } from "./refused";

it("fails with the app's reason if the app said no", async () => {
  await expect(unlessRefused(Promise.resolve(null))).resolves.toBeUndefined();
  const refused = await unlessRefused(Promise.resolve("The door is shut.")).catch((reason: unknown) => reason);
  expect(refused).toBeInstanceOf(Refused);
  expect(String(refused)).toBe("The door is shut.");
  // Anything else that goes wrong isn't the app saying no.
  await expect(unlessRefused(Promise.reject("It didn't answer."))).rejects.toBe("It didn't answer.");
});
