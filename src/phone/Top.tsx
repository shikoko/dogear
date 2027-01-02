import type { ReactNode } from "react";
import "../styles/page-top.css";

/** The name of a place, and what you can do there. */
export const Top = ({ title, children }: { title: string; children?: ReactNode }) => (
  <header className="page-top">
    <h1>{title}</h1>
    {children}
  </header>
);
