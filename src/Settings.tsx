import { useState } from "react";
import * as api from "./api";
import { CloudCopy } from "./CloudCopy";
import { Connect } from "./Connect";
import { everyone } from "./lib/people";
import { MakingNotes } from "./MakingNotes";
import { Phones, placesOf } from "./Phones";
import { RecordedApps } from "./RecordedApps";
import { Roster } from "./Roster";
import { SettingsSidebar } from "./SettingsSidebar";
import { Updates } from "./Updates";
import { useCloudCopy } from "./useCloudCopy";
import { useConnection } from "./useConnection";
import type { PeopleNow } from "./usePeople";
import { usePhones } from "./usePhones";
import "./styles/page-top.css";
import "./styles/settings.css";

export type SettingsPage = "apps" | "noting" | "ai" | "cloud" | "phones" | "people" | "updates";

const TITLES: Record<SettingsPage, string> = {
  apps: "Apps Dogear may record",
  noting: "Making a note",
  ai: "Your AI",
  cloud: "Cloud copy",
  phones: "Your iPhone",
  people: "People",
  updates: "Updates",
};

interface Props {
  now: api.Overview;
  /** Does it, and shows how things are after. True if it worked. */
  change: (asked: Promise<void>) => Promise<boolean>;
  /** To where you were before. */
  onBack: () => void;
  people: PeopleNow;
  /** The page to open first. */
  first?: SettingsPage | undefined;
}

/** The settings, a page for each kind, with a sidebar of their own. */
export function Settings({ now, change, onBack, people, first = "apps" }: Props) {
  const { settings, update } = now;
  const [page, setPage] = useState(first);
  const connection = useConnection();
  const copy = useCloudCopy();
  const places = placesOf(people.now);
  const [place, setPlace] = useState("");
  const at = (places.find((it) => it.at === place) ?? places[0])?.at ?? null;
  const phones = usePhones(at);
  return (
    <>
      <SettingsSidebar
        page={page}
        onPage={setPage}
        onBack={onBack}
        now={now}
        connection={connection.now}
        copy={copy.now}
        phones={phones.now?.phones.length ?? 0}
        people={everyone(people.now).length}
      />
      <main className="settings" key={page}>
        <header className="page-top">
          <h1 id="page">{TITLES[page]}</h1>
        </header>
        {page === "apps" && <RecordedApps now={now} change={change} />}
        {page === "noting" && <MakingNotes now={now} change={change} />}
        {page === "ai" && <Connect {...connection} />}
        {page === "cloud" && <CloudCopy {...copy} names={settings.names} />}
        {page === "phones" && <Phones {...phones} places={places} at={at} onPlace={setPlace} onSetUp={() => setPage("cloud")} />}
        {page === "people" && <Roster {...people} />}
        {page === "updates" && <Updates update={update} auto={settings.autoUpdate} change={change} />}
      </main>
    </>
  );
}
