import { Crumb } from "../Crumb";
import { Empty } from "../Empty";

/** What you had open isn't in the cloud copy any more, as a note once the PC knows that it's fixed. */
export const Gone = ({ what }: { what: string }) => (
  <>
    <Crumb />
    <Empty mood="asleep" title={`This ${what} isn't here any more`}>
      Somebody finished it, or took it away.
    </Empty>
  </>
);
