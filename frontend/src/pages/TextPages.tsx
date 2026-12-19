// Info, privacy notice (Art. 13 GDPR) and imprint (§ 5 DDG). Operator details come from
// the server configuration (BAHNSTORY_OPERATOR_*). The texts are a starting point and must
// be reviewed by the operator – see docs/privacy.md. Imprint and privacy notice are German
// only (the binding version); in English mode a note says so (V11).

import { Link } from "react-router";
import { Notice } from "../components/Notice";
import { useT } from "../i18n";
import { usePublicConfig } from "../lib/config";
import { usePage } from "../lib/hooks";
import type { Operator } from "../lib/types";

function OperatorBlock({ operator }: { operator: Operator }) {
  return (
    <address className="address">
      {operator.name}
      {operator.address && `\n${operator.address}`}
      {operator.email && (
        <>
          {"\n"}E-Mail: <a href={`mailto:${operator.email}`}>{operator.email}</a>
        </>
      )}
      {operator.phone && `\nTelefon: ${operator.phone}`}
    </address>
  );
}

/** In English mode: this page is German only. The German text keeps lang="de". */
function GermanOnly() {
  const { t, lang } = useT();
  if (lang === "de") return null;
  return (
    <Notice>
      <p>{t.pages.germanOnly}</p>
    </Notice>
  );
}

function MissingOperator() {
  return (
    <Notice tone="error">
      <p>Der Betreiber dieser Instanz hat noch keine Kontaktdaten hinterlegt.</p>
    </Notice>
  );
}

export function Imprint() {
  const heading = usePage("Impressum");
  const { config } = usePublicConfig();
  const operator = config?.operator;
  return (
    <div className="prose" lang="de">
      <GermanOnly />
      <h1 ref={heading} tabIndex={-1}>
        Impressum
      </h1>
      <p>bahnstory ist ein privates, nicht kommerzielles Hobbyprojekt.</p>
      <h2>Betreiber und Kontakt</h2>
      {operator && operator.name ? <OperatorBlock operator={operator} /> : config ? <MissingOperator /> : <p>Lade …</p>}
      <h2>Kontaktstelle nach Art. 11 und 12 DSA</h2>
      <p>
        Für Behörden, Nutzerinnen und Nutzer: {operator?.email ? <a href={`mailto:${operator.email}`}>{operator.email}</a> : "siehe oben"}.
        Kommunikation auf Deutsch oder Englisch.
      </p>
      <h2>Inhalte der Nutzerinnen und Nutzer</h2>
      <p>
        Die Storys werden von Reisenden selbst verfasst und vor der Veröffentlichung nicht geprüft. Rechtswidrige Inhalte kannst du über
        „Story beanstanden“ auf jeder Story oder per E-Mail melden; wir entfernen sie nach Kenntnis.
      </p>
    </div>
  );
}

export function Privacy() {
  const heading = usePage("Datenschutz");
  const { config } = usePublicConfig();
  const operator = config?.operator;
  return (
    <div className="prose" lang="de">
      <GermanOnly />
      <h1 ref={heading} tabIndex={-1}>
        Datenschutz
      </h1>
      <p className="lede">Kurz gesagt: kein Konto, keine Cookies, kein Tracking, keine Dienste von Dritten.</p>

      <h2>Verantwortlich</h2>
      {operator && operator.name ? <OperatorBlock operator={operator} /> : config ? <MissingOperator /> : <p>Lade …</p>}

      <h2>Was wir verarbeiten</h2>
      <ul>
        <li>
          <strong>Deine Storys.</strong> Was du in eine Story schreibst, wird gespeichert und für alle sichtbar veröffentlicht. Bitte trag
          keine Namen oder andere persönlichen Daten ein. Rechtsgrundlage: Art. 6 Abs. 1 lit. a DSGVO (du veröffentlichst freiwillig) und
          lit. f (Betrieb der Plattform).
        </li>
        <li>
          <strong>IP-Adresse.</strong> Sie wird beim Abruf technisch übertragen und kurzzeitig im Arbeitsspeicher genutzt, um Missbrauch zu
          begrenzen (Anfragen pro Zeit). Sie wird nicht gespeichert und nicht protokolliert. Wenn du eine Story beanstandest, speichern wir nur
          einen verschlüsselten Kennwert (HMAC) deiner IP-Adresse, damit dieselbe Story nicht mehrfach von dir beanstandet wird; er wird mit
          der Story gelöscht. Rechtsgrundlage: Art. 6 Abs. 1 lit. f DSGVO (Schutz vor Spam und Missbrauch).
        </li>
        <li>
          <strong>Server-Protokolle</strong> enthalten nur Methode, Pfad (ohne Suchbegriffe, Filter und Story-IDs), Statuscode und Dauer – keine
          IP-Adressen und keine Inhalte.
        </li>
        <li>
          <strong>Spam-Schutz.</strong> Dein Browser löst eine kleine Rechenaufgabe. Dabei werden keine Daten an Dritte übertragen und
          keine Merkmale deines Geräts erfasst.
        </li>
      </ul>

      <h2>Statistik, PDF-Bericht und Rohdaten</h2>
      <p>
        Die Statistik und der PDF-Bericht werden aus den öffentlichen Storys berechnet. Der Bericht enthält die Problem-Storys mit
        allen Angaben und vollständigem Kommentar, Lichtblicke in gekürzter Form. Der Rohdaten-Export (CSV oder JSON) enthält alle
        öffentlichen Angaben der Storys ungekürzt, aber keine Bearbeitungsschlüssel, Beanstandungen oder ausgeblendeten Storys. Wer
        einen Bericht oder Rohdaten herunterlädt, behält diese Kopie auch dann, wenn eine Story später gelöscht wird.
      </p>
      <p>
        bahnstory ist ein privates Hobbyprojekt. Die öffentlichen Storys können zu einem Datensatz zusammengefasst und weitergegeben
        werden, zum Beispiel für ein Forschungsprojekt oder an Verkehrsunternehmen, Aufgabenträger und die Politik. Weitergegeben werden
        nur die öffentlichen Angaben der Storys, wie sie auch im Rohdaten-Export stehen.
      </p>

      <h2>Speicher auf deinem Gerät</h2>
      <p>
        Wir setzen keine Cookies. Im lokalen Speicher deines Browsers (localStorage) legen wir nur ab, was für die von dir gewünschte
        Funktion nötig ist (§ 25 Abs. 2 Nr. 2 TDDDG):
      </p>
      <ul>
        <li>
          einen geheimen Schlüssel je Story, damit du deine eigenen Storys bearbeiten und löschen kannst. Über „Auf anderem Gerät
          bearbeiten“ kannst du ihn selbst als Link auf ein anderes Gerät übertragen; der Schlüssel steht dabei hinter dem #-Zeichen und
          wird von deinem Browser nicht an den Server gesendet,
        </li>
        <li>einen Entwurf, solange du ein Formular noch nicht abgeschickt hast,</li>
        <li>die gewählte Sprache, wenn du sie umstellst.</li>
      </ul>
      <p>Du kannst beides jederzeit über die Browser-Einstellungen löschen.</p>

      <h2>Dritte</h2>
      <p>
        Schriften, Symbole und alle anderen Dateien werden von diesem Server geladen. Es werden keine Analyse-, Werbe- oder
        Social-Media-Dienste eingebunden. Der Hosting-Anbieter verarbeitet Daten in unserem Auftrag (Art. 28 DSGVO).
      </p>

      <h2>Speicherdauer</h2>
      <p>
        Storys bleiben veröffentlicht, bis du oder wir sie löschen. Beanstandungen werden mit der Story gelöscht. Daten zum Spam-Schutz werden
        nach spätestens zehn Minuten gelöscht.
      </p>

      <h2>Deine Rechte</h2>
      <p>
        Du hast das Recht auf Auskunft, Berichtigung, Löschung, Einschränkung der Verarbeitung, Widerspruch und Datenübertragbarkeit
        (Art. 15–21 DSGVO) sowie das Recht, dich bei einer Datenschutz-Aufsichtsbehörde zu beschweren (Art. 77 DSGVO). Eine erteilte
        Einwilligung kannst du jederzeit widerrufen, indem du deine Story löschst oder uns schreibst
        {operator?.email ? (
          <>
            {" "}
            (<a href={`mailto:${operator.email}`}>{operator.email}</a>)
          </>
        ) : null}
        . Da wir keine Konten führen, gib bei Anfragen bitte den Link zur betroffenen Story an.
      </p>
    </div>
  );
}

export function Info() {
  const { lang } = useT();
  return lang === "de" ? <InfoDe /> : <InfoEn />;
}

function InfoDe() {
  const heading = usePage("So funktioniert’s");
  return (
    <div className="prose">
      <h1 ref={heading} tabIndex={-1}>
        So funktioniert’s
      </h1>
      <p className="lede">
        bahnstory sammelt Erfahrungen mit Bus und Bahn aus Sicht der Reisenden: was geplant war, was passiert ist, wie man trotzdem ans
        Ziel kam – und was es gekostet hat. Und weil nicht alles schlecht ist, auch die Lichtblicke.
      </p>

      <h2>Warum bahnstory?</h2>
      <p>
        Zugausfälle, verspätete Verbindungen und verpasste Anschlüsse prägen den Alltag vieler Bahnreisender. Offizielle Statistiken der
        Verkehrsunternehmen messen zwar einzelne Zugfahrten und definierte Pünktlichkeitsschwellen, sie bilden jedoch nicht ab, wie stark
        Störungen den tatsächlichen Reiseverlauf von Tür zu Tür verändern. Auf bahnstory halten Nutzerinnen und Nutzer daher
        problematische Bahnfahrten fest und stellen den geplanten Ablauf der tatsächlichen Reise gegenüber.
      </p>
      <p>
        Neben der ursprünglich vorgesehenen Verbindung, den aufgetretenen Problemen und der tatsächlich genutzten Route werden insbesondere
        die geplanten und tatsächlichen Start- und Zielzeiten erfasst. Daraus lässt sich die reale Tür-zu-Tür-Reisezeit berechnen und
        sichtbar machen, wo im Alltag zusätzliche Zeit verloren geht – sei es durch Wartezeiten am Startbahnhof, weil Reisende planmäßig
        losgegangen sind, durch verpasste Anschlüsse mit längeren Umsteigezeiten oder durch notwendige Umwege auf Alternativverbindungen.
        Die <Link to="/statistik">Statistik und der PDF-Bericht</Link> bündeln alle gesammelten Erfahrungsberichte, um die erlebten
        Reisezeiten transparent darzustellen und die Perspektive der Fahrgäste nachvollziehbar abzubilden.
      </p>
      <p>
        bahnstory ist ein privates Hobbyprojekt. Ziel ist, ein Gefühl dafür zu bekommen, wie viele Probleme es auf Bahnreisen gibt, und
        vielleicht einen Datensatz für die Forschung aufzubauen.
      </p>

      <h2>Ohne Anmeldung</h2>
      <p>
        Alle können Storys lesen und schreiben. Nach dem Veröffentlichen merkt sich dein Browser einen geheimen Schlüssel, mit dem du
        deine Story später bearbeiten oder löschen kannst. Über „Auf anderem Gerät bearbeiten“ nimmst du diesen Schlüssel als Link
        mit auf ein anderes Gerät.
      </p>

      <h2>So rechnen wir</h2>
      <ul>
        <li>
          <strong>Geplante Fahrzeit</strong> = geplante Ankunft − geplante Abfahrt. Liegt die Ankunft vor der Abfahrt, ist der nächste Tag
          gemeint.
        </li>
        <li>
          <strong>Verspätung</strong> = tatsächliche Ankunft − geplante Ankunft. Bis zu zwei Stunden früher gilt als „zu früh“, alles andere
          als Verspätung, auch über Mitternacht hinaus.
        </li>
        <li>
          <strong>Ø Verspätung</strong> zählt nur Fahrten mit tatsächlicher Ankunft; zu frühe Ankünfte zählen als 0 Minuten.
        </li>
        <li>
          <strong>Tür zu Tür</strong> = Ankunft am Ziel − Losgehen, wenn du die Details angibst. Fehlen diese Zeiten, nehmen wir die erste
          Abfahrt und letzte Ankunft der Teilstrecken, sonst die Hauptverbindung.
        </li>
        <li>
          <strong>Fahrzeit</strong> ist die Summe aller Teilstrecken ohne Fußwege, <strong>Wartezeit</strong> die Summe der Lücken zwischen
          den Teilstrecken.
        </li>
        <li>
          <strong>Mehrkosten insgesamt</strong> = Summe aller „mehr“ minus Summe aller „weniger“ angegebenen Beträge.
        </li>
      </ul>

      <h2>Spam-Schutz ohne Rätsel</h2>
      <p>
        Statt Bilderrätseln löst dein Gerät beim Ausfüllen im Hintergrund eine kleine Rechenaufgabe (Proof of Work). Für dich dauert das
        meist unter einer Sekunde, für Massen-Spam wird es teuer. Es werden dabei keine Daten an Dritte übertragen.
      </p>

      <h2>Moderation</h2>
      <p>
        Storys werden nicht vorab geprüft. Über „Story beanstanden“ kannst du beleidigende, rechtswidrige oder persönliche Inhalte melden.
        Nach mehreren Beanstandungen wird eine Story automatisch ausgeblendet, bis wir sie geprüft haben.
      </p>

      <p>
        <Link to="/statistik">Statistik & PDF-Bericht</Link> · <Link to="/datenschutz">Datenschutz</Link> ·{" "}
        <Link to="/impressum">Impressum</Link>
      </p>
    </div>
  );
}

function InfoEn() {
  const heading = usePage("How it works");
  return (
    <div className="prose">
      <h1 ref={heading} tabIndex={-1}>
        How it works
      </h1>
      <p className="lede">
        bahnstory collects experiences with buses and trains from the travellers’ point of view: what was planned, what happened, how
        people still got there – and what it cost. And because not everything is bad, the bright spots too.
      </p>

      <h2>Why bahnstory?</h2>
      <p>
        Cancelled trains, delayed connections and missed transfers are part of everyday life for many rail travellers. Official
        statistics of the transport companies measure individual train runs against fixed punctuality thresholds, but they do not show
        how much disruptions change the actual journey from door to door. On bahnstory, travellers therefore record problematic journeys
        and compare the planned course of the trip with what really happened.
      </p>
      <p>
        Besides the originally planned connection, the problems that occurred and the route actually taken, bahnstory records above all
        the planned and actual start and arrival times. From these, the real door-to-door travel time can be calculated, showing where
        time is lost in everyday travel – whether waiting at the starting station after leaving home as planned, through missed
        connections with longer transfer times, or through detours on alternative connections. The{" "}
        <Link to="/statistik">statistics and the PDF report</Link> bring all collected reports together to make the experienced travel
        times transparent and to show the passengers’ perspective.
      </p>
      <p>
        bahnstory is a private hobby project. The goal is to get a feeling for how many problems there are on rail journeys, and maybe
        to build a dataset for research.
      </p>

      <h2>No sign-up</h2>
      <p>
        Everyone can read and write stories. After publishing, your browser keeps a secret key with which you can edit or delete your
        story later. With “Edit on another device” you take this key to another device as a link.
      </p>

      <h2>How we calculate</h2>
      <ul>
        <li>
          <strong>Planned travel time</strong> = planned arrival − planned departure. If the arrival is before the departure, the next day
          is meant.
        </li>
        <li>
          <strong>Delay</strong> = actual arrival − planned arrival. Up to two hours earlier counts as “early”, anything else as a delay,
          even past midnight.
        </li>
        <li>
          <strong>Average delay</strong> only counts journeys with an actual arrival; early arrivals count as 0 minutes.
        </li>
        <li>
          <strong>Door to door</strong> = arrival at the destination − leaving, if you enter the details. Without these times we use the
          first departure and last arrival of the legs, otherwise the main connection.
        </li>
        <li>
          <strong>Ride time</strong> is the sum of all legs without walking, <strong>waiting time</strong> the sum of the gaps between the
          legs.
        </li>
        <li>
          <strong>Total extra costs</strong> = sum of all “more” amounts minus sum of all “less” amounts.
        </li>
      </ul>

      <h2>Spam protection without puzzles</h2>
      <p>
        Instead of picture puzzles, your device solves a small calculation in the background (proof of work). For you it usually takes
        less than a second; for mass spam it gets expensive. No data is sent to third parties.
      </p>

      <h2>Moderation</h2>
      <p>
        Stories are not checked in advance. With “Flag this story” you can report offensive, illegal or personal content. After several
        flags a story is hidden automatically until we have checked it.
      </p>

      <p>
        <Link to="/statistik">Statistics & PDF report</Link> · <Link to="/datenschutz">Privacy (German)</Link> ·{" "}
        <Link to="/impressum">Imprint (German)</Link>
      </p>
    </div>
  );
}

export function NotFound() {
  const { t } = useT();
  const heading = usePage(t.pages.notFoundTitle);
  return (
    <>
      <h1 ref={heading} tabIndex={-1}>
        {t.pages.notFoundHeading}
      </h1>
      <p className="muted">{t.pages.notFoundText}</p>
      <Link className="btn btn--primary" to="/">
        {t.pages.toHome}
      </Link>
    </>
  );
}
