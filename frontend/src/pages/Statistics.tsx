// /statistik – statistics with filters, the PDF report and the raw data export (V3, V5).

import { Download } from "lucide-react";
import { useMemo, type ReactNode } from "react";
import { Link, useSearchParams } from "react-router";
import { DurationBars } from "../components/DurationBars";
import { FilterFields, activeFilters, filterFromParams, filterToParams } from "../components/FilterFields";
import { Notice } from "../components/Notice";
import { TopList } from "../components/StatsPanel";
import { LoadingBlock } from "../components/StoryCard";
import { errorText, useT } from "../i18n";
import { api } from "../lib/api";
import { duration, int, money, monthName, monthShort, percent } from "../lib/format";
import { useLoad, usePage } from "../lib/hooks";
import type { Comparison, Filter, GroupStats, MonthStats, Stats } from "../lib/types";

export function Statistics() {
  const { t, lang } = useT();
  const heading = usePage(t.stats.title);
  const [params, setParams] = useSearchParams();
  const filter = useMemo(() => filterFromParams(params), [params]);
  const filterKey = JSON.stringify(filter);
  const stats = useLoad(() => api.stats(filter), [filterKey]);
  const setFilter = (f: Filter) => setParams(filterToParams(f, params), { replace: true });
  const active = activeFilters(filter);

  return (
    <>
      <Link className="back-link" to="/">
        ← {t.common.back}
      </Link>
      <h1 ref={heading} tabIndex={-1}>
        {t.stats.title}
      </h1>
      <p className="lede">{t.stats.lede}</p>
      <p className="small muted">{t.stats.bias}</p>

      <section className="panel filter-panel" aria-labelledby="filter-title" style={{ marginTop: 16 }}>
        <div className="filter-panel__head">
          <h2 id="filter-title">{t.filter.title}</h2>
          {active > 0 && (
            <button type="button" className="btn btn--link" onClick={() => setFilter({})}>
              {t.filter.reset}
            </button>
          )}
        </div>
        <FilterFields filter={filter} onChange={setFilter} idPrefix="sf" />
        <div className="report-link">
          <div className="report-link__actions">
            <a className="btn btn--primary" href={api.reportUrl(filter)} download>
              <Download size={20} aria-hidden="true" /> {t.stats.report}
            </a>
            <a className="btn" href={api.exportUrl("csv", filter)} download>
              <Download size={20} aria-hidden="true" /> {t.stats.exportCsv}
            </a>
            <a className="btn" href={api.exportUrl("json", filter)} download>
              <Download size={20} aria-hidden="true" /> {t.stats.exportJson}
            </a>
          </div>
          <p className="small muted">
            {t.stats.reportHint} {t.stats.reportGerman}
          </p>
          <p className="small muted">{t.stats.exportHint}</p>
        </div>
      </section>

      <div aria-live="polite" aria-busy={stats.loading}>
        {stats.loading && !stats.data && <LoadingBlock label={t.stats.loading} height={240} />}
        {stats.error && (
          <Notice tone="error">
            <p>{errorText(t, lang, stats.error)}</p>
            <button type="button" className="btn btn--link" onClick={stats.reload}>
              {t.common.retry}
            </button>
          </Notice>
        )}
      </div>
      {stats.data && <StatsBody stats={stats.data} />}
    </>
  );
}

function StatsBody({ stats }: { stats: Stats }) {
  const { t } = useT();
  if (stats.problems + stats.positives === 0) {
    return (
      <div className="empty">
        <p>{t.stats.empty}</p>
      </div>
    );
  }
  const d = stats.delay;
  return (
    <>
      <section aria-labelledby="figures-title">
        <h2 id="figures-title">{t.stats.figures}</h2>
        <dl className="stats-grid stats-grid--3">
          <Tile label={t.stats.problems} value={int(stats.problems)} />
          <Tile label={t.stats.positives} value={int(stats.positives)} tone="good" />
          <Tile label={t.stats.avgDelay} value={d.avg_minutes === null ? "–" : duration(d.avg_minutes)} tone="signal" />
          <Tile label={t.stats.medianDelay} value={d.median_minutes === null ? "–" : duration(d.median_minutes)} />
          <Tile label={t.stats.cancelled} value={percent(stats.cancelled, stats.problems)} />
          <Tile label={t.stats.balance} value={money(stats.costs.balance_cents)} />
        </dl>
        <p className="caption">
          {t.stats.totalDelay}: {duration(d.total_minutes)}
          {d.max_minutes !== null && (
            <>
              {" "}
              · {t.stats.maxDelay}: {duration(d.max_minutes)}
            </>
          )}
        </p>
      </section>

      {stats.problems > 0 && (
        <section className="panel" aria-labelledby="comparison-title">
          <h2 id="comparison-title">{t.stats.comparison}</h2>
          <p className="small muted">{t.stats.comparisonHint}</p>
          <ComparisonRow title={t.stats.door} value={stats.door} />
          <ComparisonRow title={t.stats.ride} value={stats.ride} />
          <ComparisonRow title={t.stats.wait} value={stats.wait} />
        </section>
      )}

      <Months months={stats.months} />

      {stats.places.length > 0 && (
        <GroupTable id="places" title={t.stats.places} hint={t.stats.placesHint} nameLabel={t.stats.place} rows={stats.places.slice(0, 10)} />
      )}
      {stats.lines_by_delay.length > 0 && (
        <GroupTable
          id="lines"
          title={t.stats.lines}
          hint={t.stats.linesHint(stats.line_min_mentions)}
          nameLabel={t.stats.line}
          rows={stats.lines_by_delay.slice(0, 10)}
        />
      )}
      {(stats.lines_by_cancellation.length > 0 || stats.places_by_cancellation.length > 0) && (
        <div className="duo">
          <CancelList id="lines-cancel" title={t.stats.linesCancel} rows={stats.lines_by_cancellation} />
          <CancelList id="places-cancel" title={t.stats.placesCancel} rows={stats.places_by_cancellation} />
        </div>
      )}

      {stats.problems > 0 && (
        <div className="duo">
          <div className="panel">
            <TopList id="reasons-title" title={t.stats.reasons} items={stats.reasons} labels={t.labels.reasonShort} total={stats.problems} />
          </div>
          <div className="panel">
            <TopList
              id="alternatives-title"
              title={t.stats.alternatives}
              items={stats.alternatives}
              labels={t.labels.alternativeShort}
              total={stats.problems}
            />
          </div>
        </div>
      )}

      {(stats.refunds.length > 0 || stats.costs.extra_cents > 0) && (
        <section className="panel" aria-labelledby="refunds-title">
          <h2 id="refunds-title">{t.stats.refunds}</h2>
          <div className="duo">
            <TopList id="refund-status" title={t.stats.refundStatus} items={stats.refunds} labels={t.labels.refund} total={stats.problems} />
            <dl className="facts facts--stack">
              <div>
                <dt>{t.stats.costsExtra}</dt>
                <dd>{money(stats.costs.extra_cents)}</dd>
              </div>
              <div>
                <dt>{t.stats.costsRefunded}</dt>
                <dd>{money(stats.costs.refunded_cents)}</dd>
              </div>
              <div>
                <dt>{t.stats.costsClaimed}</dt>
                <dd>{money(stats.costs.claimed_cents)}</dd>
              </div>
              <div>
                <dt>{t.stats.costsOpen}</dt>
                <dd>{money(stats.costs.not_refunded_cents)}</dd>
              </div>
            </dl>
          </div>
        </section>
      )}

      {stats.positives > 0 && stats.tags.length > 0 && (
        <div className="panel">
          <TopList id="tags-title" title={t.stats.tags} items={stats.tags} labels={t.labels.tags} total={stats.positives} limit={8} />
        </div>
      )}

      <p className="caption">{t.common.selfReported}</p>
    </>
  );
}

function Tile({ label, value, tone }: { label: string; value: string; tone?: "signal" | "good" }) {
  return (
    <div className={`stat${tone ? ` stat--${tone}` : ""}`}>
      <dt>{label}</dt>
      <dd>{value}</dd>
    </div>
  );
}

function ComparisonRow({ title, value }: { title: string; value: Comparison }) {
  const { t } = useT();
  if (!value.stories || value.avg_planned === null) return null;
  return (
    <div className="comparison">
      <h3 className="comparison__title">
        {title} <span className="muted small">({t.stats.basedOn(value.stories)})</span>
      </h3>
      <DurationBars
        planned={Math.round(value.avg_planned)}
        actual={value.avg_actual === null ? null : Math.round(value.avg_actual)}
      />
    </div>
  );
}

function Months({ months }: { months: MonthStats[] }) {
  const { t } = useT();
  const withData = months.filter((m) => m.stories > 0);
  if (!withData.length) return null;
  const max = Math.max(...months.map((m) => m.stories), 1);
  return (
    <section className="panel" aria-labelledby="months-title">
      <h2 id="months-title">{t.stats.months}</h2>
      <div className="month-chart" aria-hidden="true" title={t.stats.monthsChart}>
        {months.map((m, i) => (
          <div key={m.month} className="month-chart__col">
            <div className="month-chart__bar" style={{ height: `${Math.round((m.stories / max) * 100)}%` }} />
            <span className="month-chart__label">{i % 3 === 0 || i === months.length - 1 ? monthShort(m.month) : ""}</span>
          </div>
        ))}
      </div>
      <TableWrap labelId="months-title">
        <table className="data-table">
          <thead>
            <tr>
              <th scope="col">{t.stats.month}</th>
              <th scope="col" className="num">
                {t.stats.stories}
              </th>
              <th scope="col" className="num">
                {t.stats.avg}
              </th>
              <th scope="col" className="num">
                {t.stats.sum}
              </th>
              <th scope="col" className="num">
                {t.stats.cancellations}
              </th>
              <th scope="col" className="num">
                {t.stats.extra}
              </th>
            </tr>
          </thead>
          <tbody>
            {[...withData].reverse().map((m) => (
              <tr key={m.month}>
                <th scope="row">{monthName(m.month)}</th>
                <td className="num">{int(m.stories)}</td>
                <td className="num">{m.avg_delay === null ? "–" : duration(m.avg_delay)}</td>
                <td className="num">{duration(m.total_delay)}</td>
                <td className="num">{int(m.cancelled)}</td>
                <td className="num">{money(m.extra_cents)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </TableWrap>
    </section>
  );
}

function TableWrap({ labelId, children }: { labelId: string; children: ReactNode }) {
  // Focusable so keyboard users can scroll wide tables on small screens.
  return (
    <div className="table-wrap" role="region" aria-labelledby={labelId} tabIndex={0}>
      {children}
    </div>
  );
}

function GroupTable({ id, title, hint, nameLabel, rows }: { id: string; title: string; hint: string; nameLabel: string; rows: GroupStats[] }) {
  const { t } = useT();
  return (
    <section className="panel" aria-labelledby={`${id}-title`}>
      <h2 id={`${id}-title`}>{title}</h2>
      <p className="small muted">{hint}</p>
      <TableWrap labelId={`${id}-title`}>
        <table className="data-table">
          <thead>
            <tr>
              <th scope="col">{nameLabel}</th>
              <th scope="col" className="num">
                {t.stats.stories}
              </th>
              <th scope="col" className="num">
                {t.stats.avg}
              </th>
              <th scope="col" className="num">
                {t.stats.sum}
              </th>
              <th scope="col" className="num">
                {t.stats.cancellations}
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.name}>
                <th scope="row">{r.name}</th>
                <td className="num">{int(r.stories)}</td>
                <td className="num">{r.avg_delay === null ? "–" : duration(r.avg_delay)}</td>
                <td className="num">{duration(r.total_delay)}</td>
                <td className="num">{int(r.cancelled)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </TableWrap>
    </section>
  );
}

function CancelList({ id, title, rows }: { id: string; title: string; rows: GroupStats[] }) {
  if (!rows.length) return null;
  return (
    <div className="panel">
      <TopList
        id={id}
        title={title}
        items={rows.map((r) => ({ key: r.name, count: r.cancelled }))}
        labels={Object.fromEntries(rows.map((r) => [r.name, r.name]))}
        limit={5}
      />
    </div>
  );
}
