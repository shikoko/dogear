import { useEffect } from "react";

/** No other bar of the browser takes this much. */
const AT_LEAST = 120;

/** An iPhone's keyboard goes over the page and moves it up. With this, the page is as high as what's left over it, so that
 *  what you type and the buttons under it stay in sight (styles/phone.css). */
export function useKeyboard() {
  useEffect(() => {
    const seen = window.visualViewport;
    if (!seen) return;
    const page = document.documentElement;
    function fit() {
      const isOpen = seen !== null && window.innerHeight - seen.height > AT_LEAST;
      page.classList.toggle("with-keyboard", isOpen);
      if (!isOpen || !seen) return page.style.removeProperty("--left-over");
      page.style.setProperty("--left-over", `${seen.height}px`);
      if (seen.offsetTop > 0) window.scrollTo(0, 0);
    }
    seen.addEventListener("resize", fit);
    seen.addEventListener("scroll", fit);
    return () => {
      seen.removeEventListener("resize", fit);
      seen.removeEventListener("scroll", fit);
    };
  }, []);
}
