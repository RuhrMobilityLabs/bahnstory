import { Check } from "lucide-react";
import { useT } from "../i18n";
import type { InputHTMLAttributes, ReactNode, SelectHTMLAttributes, TextareaHTMLAttributes } from "react";

interface FieldShellProps {
  id: string;
  label: ReactNode;
  hint?: ReactNode;
  error?: string;
  optional?: boolean;
  children: ReactNode;
}

/** Ids for the hint and error elements of a field (for aria-describedby). */
export function describedBy(id: string, hint?: unknown, error?: string) {
  return [hint ? `${id}-hint` : "", error ? `${id}-error` : ""].filter(Boolean).join(" ") || undefined;
}

export function FieldShell({ id, label, hint, error, optional, children }: FieldShellProps) {
  const { t } = useT();
  return (
    <div className="field">
      <label className="field__label" htmlFor={id}>
        {label}
        {optional && <span className="field__optional"> ({t.common.optional})</span>}
      </label>
      {hint && (
        <p className="field__hint" id={`${id}-hint`}>
          {hint}
        </p>
      )}
      {children}
      {error && (
        <p className="field__error" id={`${id}-error`}>
          {error}
        </p>
      )}
    </div>
  );
}

type InputProps = Omit<FieldShellProps, "children"> & InputHTMLAttributes<HTMLInputElement>;

export function TextField({ id, label, hint, error, optional, className, ...rest }: InputProps) {
  return (
    <FieldShell id={id} label={label} hint={hint} error={error} optional={optional}>
      <input
        id={id}
        className={`input ${className ?? ""}`}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy(id, hint, error)}
        {...rest}
      />
    </FieldShell>
  );
}

type SelectProps = Omit<FieldShellProps, "children"> & SelectHTMLAttributes<HTMLSelectElement> & { children: ReactNode };

export function SelectField({ id, label, hint, error, optional, children, ...rest }: SelectProps) {
  return (
    <FieldShell id={id} label={label} hint={hint} error={error} optional={optional}>
      <select
        id={id}
        className="select"
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy(id, hint, error)}
        {...rest}
      >
        {children}
      </select>
    </FieldShell>
  );
}

type TextareaProps = Omit<FieldShellProps, "children"> & TextareaHTMLAttributes<HTMLTextAreaElement> & { maxChars: number };

export function TextareaField({ id, label, hint, error, optional, maxChars, value, ...rest }: TextareaProps) {
  const { t } = useT();
  const length = typeof value === "string" ? [...value].length : 0;
  return (
    <FieldShell id={id} label={label} hint={hint} error={error} optional={optional}>
      <textarea
        id={id}
        className="textarea"
        value={value}
        aria-invalid={error ? true : undefined}
        aria-describedby={[describedBy(id, hint, error), `${id}-count`].filter(Boolean).join(" ")}
        {...rest}
      />
      <p className="counter" id={`${id}-count`}>
        {t.common.charsCount(length, maxChars)}
      </p>
    </FieldShell>
  );
}

interface Option<T extends string> {
  value: T;
  label: string;
}

interface ChoiceGroupProps<T extends string> {
  name: string;
  legend: ReactNode;
  hint?: ReactNode;
  error?: string;
  options: Option<T>[];
  /** Selected values: array for checkboxes, single value for radios. */
  value: T[];
  onChange: (value: T[]) => void;
  multiple?: boolean;
  variant?: "signal" | "good";
  layout?: "chips" | "tiles";
  /** Values that cannot be combined with any other (e.g. "did not travel"). */
  exclusive?: T[];
  columns4?: boolean;
}

/** Checkbox chips or radio tiles in a fieldset (DS-C9, DS-C10). Native inputs. */
export function ChoiceGroup<T extends string>({
  name,
  legend,
  hint,
  error,
  options,
  value,
  onChange,
  multiple = true,
  variant = "signal",
  layout = "chips",
  exclusive = [],
  columns4,
}: ChoiceGroupProps<T>) {
  const id = `fs-${name}`;
  const toggle = (option: T, checked: boolean) => {
    if (!multiple) return onChange([option]);
    if (!checked) return onChange(value.filter((v) => v !== option));
    if (exclusive.includes(option)) return onChange([option]);
    return onChange([...value.filter((v) => !exclusive.includes(v)), option]);
  };
  const containerClass =
    layout === "tiles" ? `tiles${columns4 ? " tiles--4" : ""}` : `chips${variant === "good" ? " chips--good" : ""}`;
  return (
    <fieldset
      className={`fieldset${error ? " fieldset--error" : ""}`}
      id={id}
      aria-describedby={describedBy(id, hint, error)}
      tabIndex={-1}
    >
      <legend className="legend">{legend}</legend>
      {hint && (
        <p className="field__hint" id={`${id}-hint`}>
          {hint}
        </p>
      )}
      {error && (
        <p className="field__error" id={`${id}-error`} style={{ marginBottom: 10 }}>
          {error}
        </p>
      )}
      <div className={containerClass}>
        {options.map((option) => {
          const checked = value.includes(option.value);
          return (
            <label key={option.value} className={layout === "tiles" ? "tile" : "chip-option"}>
              <input
                type={multiple ? "checkbox" : "radio"}
                name={name}
                value={option.value}
                checked={checked}
                onChange={(e) => toggle(option.value, e.target.checked)}
              />
              {layout === "chips" && (
                <span className="chip-option__box" aria-hidden="true">
                  <Check size={14} strokeWidth={3} />
                </span>
              )}
              {option.label}
            </label>
          );
        })}
      </div>
    </fieldset>
  );
}

export function optionsFrom<T extends string>(labels: Record<T, string>): Option<T>[] {
  return (Object.keys(labels) as T[]).map((value) => ({ value, label: labels[value] }));
}
