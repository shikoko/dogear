import { type ReactNode, useState } from "react";
import { PixelButton } from "./PixelButton";

interface Props {
  /** What it's about, and what happens once you're sure. */
  words: ReactNode;
  about: ReactNode;
  /** The button before that, and what it says when you're sure. */
  does: string;
  yes: string;
  no: string;
  busy?: boolean;
  onYes: () => void;
}

/** A button for something that isn't undone with another one. It first says what that does, and asks. */
export function Sure({ words, about, does, yes, no, busy = false, onYes }: Props) {
  const [asking, setAsking] = useState(false);
  return (
    <>
      <p>{asking ? about : words}</p>
      <div className="row">
        {asking ? (
          <>
            <PixelButton
              disabled={busy}
              onClick={() => {
                setAsking(false);
                onYes();
              }}
            >
              {yes}
            </PixelButton>
            <PixelButton onClick={() => setAsking(false)}>{no}</PixelButton>
          </>
        ) : (
          <PixelButton disabled={busy} onClick={() => setAsking(true)}>
            {does}
          </PixelButton>
        )}
      </div>
    </>
  );
}
