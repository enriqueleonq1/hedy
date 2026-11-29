import type { ReactNode } from "react";

/**
 * The one way to show more ("Cómo funciona", "Avanzado"): a quiet button whose
 * › turns down when open. The caller renders what it controls (`controls`).
 */
export function Disclosure({
  open,
  controls,
  onToggle,
  label,
  children,
}: {
  open: boolean;
  /** The id of what it shows and hides. */
  controls: string;
  onToggle: () => void;
  /** An accessible name, when the visible text is not enough. */
  label?: string;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      className="disclosure disclosure--quiet"
      aria-expanded={open}
      aria-controls={controls}
      aria-label={label}
      onClick={onToggle}
    >
      <span className="disclosure__mark" aria-hidden>
        ›
      </span>
      {children}
    </button>
  );
}
