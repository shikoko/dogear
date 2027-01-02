import { took } from "./lib/runs";
import { useNow } from "./useNow";

/** "42 s left" until then, and each second a new one. Nothing once it's there. */
export const TimeLeft = ({ until }: { until: string | null | undefined }) => (until ? <Left key={until} until={until} /> : null);

function Left({ until }: { until: string }) {
  const left = Math.ceil((Date.parse(until) - useNow(true)) / 1000);
  return left > 0 && <span className="time-left">{took(left)} left</span>;
}
