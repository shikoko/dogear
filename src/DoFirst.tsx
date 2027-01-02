import { CopyButton } from "./CopyButton";
import type { Branch } from "./lib/checking";

/** What to do before a fix shows, and the branch it's on, if Claude said. */
export function DoFirst({ branch: { name, steps } }: { branch: Branch }) {
  if (!name && steps.length === 0) return null;
  return (
    <section className="do-first">
      <h2>{steps.length > 0 ? "Do this first" : "Where the fix is"}</h2>
      {steps.length > 0 && (
        <ol>
          {steps.map((step) => (
            <li key={step}>{step}</li>
          ))}
        </ol>
      )}
      {name && (
        <p>
          On the branch <code>{name}</code> <CopyButton key={name} text={name} what="the branch's name" />
        </p>
      )}
    </section>
  );
}
