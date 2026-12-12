import { Languages, Plus } from "lucide-react";
import { Link, Outlet, useLocation } from "react-router";
import { useT } from "../i18n";
import { LogoMark } from "./Logo";

export function Layout() {
  const { t, setLang } = useT();
  const { pathname } = useLocation();
  // Hide "new" actions on form pages so they never cover inputs.
  const onForm = pathname.startsWith("/neu") || pathname.endsWith("/bearbeiten") || pathname.startsWith("/admin");
  const other = t.layout.switchToLang;
  return (
    <>
      <a className="skip-link" href="#main">
        {t.layout.skip}
      </a>
      <header className="topbar">
        <div className="wrap">
          <Link className="logo" to="/" aria-label={t.layout.home}>
            <LogoMark />
            <span className="logo__text" aria-hidden="true">
              bahn<span>story</span>
            </span>
          </Link>
          {!onForm && (
            <Link className="btn btn--signal btn--new" to="/neu">
              <Plus size={20} aria-hidden="true" /> {t.common.newStory}
            </Link>
          )}
        </div>
      </header>
      <main id="main" tabIndex={-1}>
        <div className="wrap">
          <Outlet />
        </div>
      </main>
      <footer className="footer">
        <div className="wrap">
          <nav aria-label={t.layout.footerNav}>
            <ul>
              <li>
                <Link to="/info">{t.layout.info}</Link>
              </li>
              <li>
                <Link to="/statistik">{t.layout.stats}</Link>
              </li>
              <li>
                <Link to="/datenschutz">{t.layout.privacy}</Link>
              </li>
              <li>
                <Link to="/impressum">{t.layout.imprint}</Link>
              </li>
            </ul>
          </nav>
          <p>
            <button type="button" className="btn btn--link lang-switch" lang={other} onClick={() => setLang(other)}>
              <Languages size={18} aria-hidden="true" />
              <span className="sr-only">{t.layout.switchHint}: </span>
              {t.layout.switchTo}
            </button>
          </p>
          <p>{t.layout.footerNote}</p>
        </div>
      </footer>
      {!onForm && (
        <Link className="fab" to="/neu" aria-label={t.common.newStoryLong}>
          <Plus size={30} aria-hidden="true" />
        </Link>
      )}
    </>
  );
}
