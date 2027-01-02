import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { Phone } from "./Phone";
import "../styles/theme.css";
import "../styles/dots.css";
import "../styles/pixels.css";
import "../styles/notebook.css";
import "./styles/fonts.css";
import "./styles/phone.css";

// Safari only shows that something is pressed on a page that listens for it.
document.addEventListener("touchstart", () => {}, { passive: true });

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <Phone />
    </StrictMode>,
  );
}
