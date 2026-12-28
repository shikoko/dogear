import { Switch } from "./Switch";

interface Props {
  count: number;
  number: number;
  /** An older one is beside it. */
  beside: boolean;
  disabled: boolean;
  onNumber: (number: number) => void;
  onBeside: (beside: boolean) => void;
}

/** Which version of a film to see, and whether an older one is beside it. Nothing for a film with only one. */
export function FilmVersions({ count, number, beside, disabled, onNumber, onBeside }: Props) {
  if (count < 2) return null;
  const versions = Array.from({ length: count }, (_, at) => ({ is: at + 1, name: String(at + 1) }));
  return (
    <fieldset className="versions" disabled={disabled}>
      <span className="caps">Version</span>
      <Switch label="Version" choices={versions} chosen={number} onChoose={onNumber} />
      <button type="button" aria-pressed={beside} disabled={number === 1} title="Plays it beside the version before it" onClick={() => onBeside(!beside)}>
        Side by side
      </button>
    </fieldset>
  );
}
