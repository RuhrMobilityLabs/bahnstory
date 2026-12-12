import { AlertTriangle, CheckCircle2, Info } from "lucide-react";
import { useEffect, useRef, type ReactNode } from "react";

type Tone = "info" | "error" | "success";

const ICONS = { info: Info, error: AlertTriangle, success: CheckCircle2 };

/** Inline notice (DS-C19). Pass `live` for messages that appear after an action. */
export function Notice({
  tone = "info",
  children,
  live,
  autoFocus,
}: {
  tone?: Tone;
  children: ReactNode;
  live?: boolean;
  /** Move focus here on mount, so screen readers read a message that arrives with a new page. */
  autoFocus?: boolean;
}) {
  const Icon = ICONS[tone];
  const role = live ? (tone === "error" ? "alert" : "status") : undefined;
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (autoFocus) ref.current?.focus();
  }, [autoFocus]);
  return (
    <div
      ref={ref}
      tabIndex={autoFocus ? -1 : undefined}
      className={`notice${tone !== "info" ? ` notice--${tone}` : ""}`}
      role={role}
    >
      <Icon size={20} aria-hidden="true" />
      <div>{children}</div>
    </div>
  );
}
