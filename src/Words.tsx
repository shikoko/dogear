import { Fragment } from "react";
import { PageLink } from "./PageLink";
import { bitsOf } from "./lib/links";

/** What Claude wrote, with what it put between backticks as code, and links to pages of the wiki. */
export const Words = ({ text }: { text: string }) =>
  bitsOf(text).map((bit, index) => {
    if (bit.is === "code") return <code key={index}>{bit.text}</code>;
    if (bit.is === "link") return <PageLink key={index} {...bit} />;
    if (bit.is === "strong") {
      return (
        <b key={index}>
          <Words text={bit.text} />
        </b>
      );
    }
    return <Fragment key={index}>{bit.text}</Fragment>;
  });
