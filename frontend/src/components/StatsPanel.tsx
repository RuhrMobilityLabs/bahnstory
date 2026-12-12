import { useT } from "../i18n";
import { duration, int, money } from "../lib/format";
import type { Count, Stats } from "../lib/types";

/** Horizontal top list with decorative bars (counts are text). */
export function TopList<K extends string>({
  title,
  items,
  labels,
  total,
  limit = 5,
  id,
}: {
  title: string;
  items: Count<K>[];
  labels: Record<K, string>;
  /** For screen readers: "3 von 12". */
  total?: number;
  limit?: number;
  id: string;
}) {
  const { t } = useT();
  if (!items.length) return null;
  const max = Math.max(...items.map((i) => i.count));
  return (
    <section aria-labelledby={id}>
      <h3 id={id} className="top-list__title">
        {title}
      </h3>
      <ul className="top-list">
        {items.slice(0, limit).map((item) => (
          <li key={item.key}>
            <span>{labels[item.key] ?? item.key}</span>
            <span className="num">
              {int(item.count)}
              {total !== undefined && <span className="sr-only"> {t.stats.ofTotal(total)}</span>}
            </span>
            <span className="bar" aria-hidden="true">
              <span style={{ width: `${Math.round((item.count / max) * 100)}%` }} />
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Four key figures for the home page. */
export function StatsPanel({ stats }: { stats: Stats }) {
  const { t } = useT();
  return (
    <section aria-labelledby="stats-title">
      <h2 id="stats-title" className="sr-only">
        {t.statsPanel.title}
      </h2>
      <dl className="stats-grid">
        <div className="stat">
          <dt>{t.statsPanel.problems}</dt>
          <dd>{int(stats.problems)}</dd>
        </div>
        <div className="stat stat--signal">
          <dt>
            <span aria-hidden="true">Ø</span>
            <span className="sr-only">{t.statsPanel.avgPrefix}</span> {t.statsPanel.avgDelay}
          </dt>
          <dd>{stats.delay.avg_minutes === null ? "–" : duration(stats.delay.avg_minutes)}</dd>
        </div>
        <div className="stat">
          <dt>{t.statsPanel.extraCosts}</dt>
          <dd>{money(stats.costs.balance_cents)}</dd>
        </div>
        <div className="stat stat--good">
          <dt>{t.statsPanel.positives}</dt>
          <dd>{int(stats.positives)}</dd>
        </div>
      </dl>
    </section>
  );
}
