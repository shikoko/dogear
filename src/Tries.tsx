import { Fragment } from "react";
import { Additions, type Edit } from "./Additions";
import type { Listed } from "./api";
import { ByYou } from "./By";
import { FirstThere } from "./FirstThere";
import { address } from "./lib/address";
import { PreviewLabel } from "./PreviewLabel";

interface Props {
  listed: Listed;
  /** If you can change what you added. */
  edit?: Edit;
}

/** What happened after you made the note, in order: what you added, the fixes that didn't do it, and what you said about them. */
export function Tries({ listed, edit }: Props) {
  const { stillWrong = [] } = listed.note;
  const tries = stillWrong.map((again, index) => (
    <Fragment key={index}>
      <Additions listed={listed} tries={index} edit={edit} />
      <section>
        {again.fix && (
          <>
            <h2>A fix that didn&apos;t do it</h2>
            <p>{again.fix}</p>
            {again.fixIsPreview && (again.fixVideo || again.fixPicture) && <PreviewLabel />}
            {again.fixVideo ? (
              <video src={address(listed, again.fixVideo)} aria-label="That fix" controls preload="metadata" />
            ) : (
              again.fixPicture && <FirstThere from={[address(listed, again.fixPicture)]} alt="That fix" loading="lazy" />
            )}
          </>
        )}
        <h2>
          <ByYou project={listed.project} by={again.by} you="What you said was still wrong" other={(name) => <>What {name} said was still wrong</>} />
        </h2>
        <p>{again.text}</p>
        {again.clip ? (
          <video src={address(listed, again.clip)} aria-label="The app then" controls preload="metadata" />
        ) : (
          again.picture && <FirstThere from={[address(listed, again.picture)]} alt="The app then" loading="lazy" />
        )}
      </section>
    </Fragment>
  ));
  return (
    <>
      {tries}
      <Additions listed={listed} tries={stillWrong.length} edit={edit} />
    </>
  );
}
