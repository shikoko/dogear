import type { ToScan } from "./phonesApi";
import { PixelButton } from "./PixelButton";

interface Props {
  code: ToScan;
  /** An iPhone's camera has read it. */
  scanned: boolean;
  onHide: () => void;
}

/** The code to scan, and what to do with it. It goes away by itself once an iPhone is in. */
export const PhoneCode = ({ code: { rows, letters, until }, scanned, onHide }: Props) => (
  <div className="with-code">
    <Picture rows={rows} />
    <div>
      <ol>
        <li>
          <i>1</i>
          <b>Scan this with the iPhone&apos;s camera</b>
        </li>
        <li>
          <i>2</i>
          <b>Do what it says there</b>
        </li>
      </ol>
      {scanned ? (
        <p role="status">It was scanned. Open Dogear from the iPhone&apos;s Home Screen now.</p>
      ) : (
        <p>It lets in one iPhone, until {new Date(until).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}. Don&apos;t show it to anyone.</p>
      )}
      <p>
        If it asks for the letters: <code>{letters}</code>
      </p>
      <PixelButton onClick={onHide}>Hide it</PixelButton>
    </div>
  </div>
);

/** As much room around it as a camera needs. */
const ROOM = 4;

/** Dark on light, or not every camera can read it. */
const Picture = ({ rows }: { rows: string[] }) => {
  const size = rows.length + 2 * ROOM;
  const dark = rows.flatMap((row, y) => [...row].map((it, x) => (it === "#" ? `M${x} ${y}h1v1h-1z` : "")));
  return (
    <svg className="code" viewBox={`${-ROOM} ${-ROOM} ${size} ${size}`} role="img" aria-label="The code to scan">
      <path d={dark.join("")} />
    </svg>
  );
};
