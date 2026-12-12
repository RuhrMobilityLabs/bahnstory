import { useT } from "../i18n";

/** "Köln → Bonn" with the arrow hidden from screen readers ("Köln nach Bonn"). */
export function RouteName({ origin, destination }: { origin: string; destination: string }) {
  const { t } = useT();
  return (
    <>
      {origin} <span aria-hidden="true">→</span>
      <span className="sr-only"> {t.common.to} </span> {destination}
    </>
  );
}
