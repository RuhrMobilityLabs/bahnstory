import { useEffect, useId, useRef, useState } from "react";
import { useT } from "../i18n";
import { api } from "../lib/api";
import { useDebounced } from "../lib/hooks";
import { FieldShell, describedBy } from "./Fields";

interface Props {
  id: string;
  /** Extra attributes for the input, e.g. autoCapitalize. */
  maxLength?: number;
  label: string;
  value: string;
  onChange: (value: string) => void;
  error?: string;
  hint?: string;
  placeholder?: string;
}

/** Place input with suggestions – ARIA 1.2 combobox pattern (DS-C8, F4).
 * Free text is always allowed; suggestions only help. */
export function PlaceInput({ id, label, value, onChange, error, hint, placeholder, maxLength = 80 }: Props) {
  const { t } = useT();
  const listId = useId();
  const [suggestions, setSuggestions] = useState<string[]>([]);
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(-1);
  const typed = useRef(false);
  const query = useDebounced(value, 150);

  useEffect(() => {
    if (!typed.current || query.trim().length < 2) {
      setSuggestions([]);
      return;
    }
    let current = true;
    api.places(query.trim()).then(
      (list) => {
        if (!current) return;
        const filtered = list.filter((s) => s !== query.trim());
        setSuggestions(filtered);
        setOpen(filtered.length > 0);
        setActive(-1);
      },
      () => current && setSuggestions([]),
    );
    return () => {
      current = false;
    };
  }, [query]);

  const expanded = open && suggestions.length > 0;

  const choose = (place: string) => {
    typed.current = false;
    onChange(place);
    setOpen(false);
    setSuggestions([]);
    setActive(-1);
  };

  const onKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "ArrowDown") {
      if (!suggestions.length) return;
      e.preventDefault();
      setOpen(true);
      setActive((i) => (i + 1) % suggestions.length);
    } else if (e.key === "ArrowUp") {
      if (!expanded) return;
      e.preventDefault();
      setActive((i) => (i <= 0 ? suggestions.length - 1 : i - 1));
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (expanded && active >= 0) {
        choose(suggestions[active]!);
        return;
      }
      // Like the "next" key on mobile keyboards: go to the next field instead of submitting.
      setOpen(false);
      const form = e.currentTarget.form;
      if (!form) return;
      const fields = Array.from(form.querySelectorAll<HTMLElement>("input:not([tabindex='-1']), select, textarea"));
      fields[fields.indexOf(e.currentTarget) + 1]?.focus();
    } else if (e.key === "Escape") {
      if (expanded) {
        e.preventDefault();
        setOpen(false);
        setActive(-1);
      }
    }
  };

  return (
    <FieldShell id={id} label={label} hint={hint} error={error}>
      <div className="combo">
        <input
          id={id}
          className="input"
          type="text"
          role="combobox"
          aria-autocomplete="list"
          aria-expanded={expanded}
          aria-controls={listId}
          aria-activedescendant={expanded && active >= 0 ? `${listId}-${active}` : undefined}
          aria-invalid={error ? true : undefined}
          aria-describedby={describedBy(id, hint, error)}
          autoComplete="off"
          autoCapitalize="words"
          spellCheck={false}
          enterKeyHint="next"
          maxLength={maxLength}
          placeholder={placeholder}
          value={value}
          onChange={(e) => {
            typed.current = true;
            onChange(e.target.value);
          }}
          onKeyDown={onKeyDown}
          onBlur={() => setOpen(false)}
          onFocus={() => suggestions.length && setOpen(true)}
        />
        <ul className="combo__list" id={listId} role="listbox" aria-label={t.form.suggestions(label)} hidden={!expanded}>
          {suggestions.map((place, i) => (
            <li
              key={place}
              id={`${listId}-${i}`}
              role="option"
              aria-selected={i === active}
              className="combo__option"
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => choose(place)}
            >
              <Highlight text={place} query={value} />
            </li>
          ))}
        </ul>
        <span className="sr-only" aria-live="polite">
          {expanded ? t.form.suggestionsCount(suggestions.length) : ""}
        </span>
      </div>
    </FieldShell>
  );
}

function Highlight({ text, query }: { text: string; query: string }) {
  const q = query.trim().toLowerCase();
  const index = q ? text.toLowerCase().indexOf(q) : -1;
  if (index < 0) return <>{text}</>;
  return (
    <>
      {text.slice(0, index)}
      <mark>{text.slice(index, index + q.length)}</mark>
      {text.slice(index + q.length)}
    </>
  );
}
