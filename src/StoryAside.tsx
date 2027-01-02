import { useState } from "react";
import { type Aside, bringStoryBack, leaveStory } from "./api";
import { useNameOf } from "./useNameOf";

interface Props {
  aside: Aside;
  change: (asked: Promise<void>) => Promise<boolean>;
}

/** A test run was cut off before your story came back. You can have it back from here. */
export function StoryAside({ aside: { project, why }, change }: Props) {
  const app = useNameOf()(project);
  const [comes, setComes] = useState(false);
  async function bring() {
    setComes(true);
    await change(bringStoryBack(project));
    setComes(false);
  }
  return (
    <div className="problem is-news" role="status">
      {comes ? (
        `Your story is coming back. Leave ${app} open.`
      ) : (
        <>
          {why ? `Your story isn't back yet. ${why}` : `A test run in ${app} was cut off, so your story is still put aside.`}
          <span className="its-answers">
            <button type="button" className="quiet" onClick={() => void bring()}>
              Bring it back
            </button>
            <button type="button" className="quiet" onClick={() => void change(leaveStory(project))}>
              Not now
            </button>
          </span>
        </>
      )}
    </div>
  );
}
