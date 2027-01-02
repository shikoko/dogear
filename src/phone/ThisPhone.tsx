import { Crumb } from "../Crumb";
import { PixelButton, StateLine } from "../PixelButton";
import { Name } from "../Name";
import type { Back } from "../useBack";
import type { Look } from "./server";
import type { PhoneNow } from "./usePhone";
import "../styles/settings.css";

interface Props {
  back: Back;
  me: Look["me"];
  phone: PhoneNow;
}

/** The phone's own settings. There are only three. */
export const ThisPhone = ({ back, me, phone }: Props) => (
  <>
    <Crumb back={back} />
    <main className="settings this-phone">
      <header className="page-top">
        <h1>This iPhone</h1>
      </header>
      <div className="cards">
        <div className="choice">
          <span>Signed in</span>
          {me.name && <Name person={me} />}
          <p>{me.isOwner ? "You see all the projects in your cloud copy." : "You see the projects that are shared with you."}</p>
        </div>
        <div className="choice">
          <span>Face ID</span>
          <StateLine on={me.locks}>{me.locks ? "On" : "Off"}</StateLine>
          <p>{me.locks ? "It's asked when you come back after 5 minutes." : "Whoever can open your iPhone can open Dogear."}</p>
          <PixelButton onClick={() => void phone.lock(!me.locks)}>{me.locks ? "Turn it off" : "Turn it on"}</PixelButton>
        </div>
        <div className="choice">
          <span>Take this iPhone out</span>
          <p>It forgets everything. To come back, make a new code on your PC.</p>
          <PixelButton onClick={() => void phone.leave()}>Take it out</PixelButton>
        </div>
      </div>
    </main>
  </>
);
