import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";

import { useT } from "../../i18n";

type ToastKind = "info" | "error";

/** A button in the toast ("Deshacer"); pressing it closes the toast. */
export interface ToastAction {
  label: string;
  onClick: () => void;
}

export interface ToastOptions {
  action?: ToastAction;
  /** More than one button ("Usar siempre oscuro", "Deshacer"), in order. */
  actions?: ToastAction[];
  /** How long it stays; 6 s by default. */
  durationMs?: number;
}

interface ToastItem {
  id: number;
  kind: ToastKind;
  text: string;
  actions: ToastAction[];
  durationMs: number;
}

interface ToastApi {
  info(text: string, options?: ToastOptions): void;
  error(text: string): void;
}

const ToastContext = createContext<ToastApi | null>(null);
const DURATION_MS = 6000;

export function ToastProvider({ children }: { children: ReactNode }) {
  const [items, setItems] = useState<ToastItem[]>([]);

  const dismiss = useCallback((id: number) => {
    setItems((all) => all.filter((item) => item.id !== id));
  }, []);

  const push = useCallback((kind: ToastKind, text: string, options?: ToastOptions) => {
    const id = Date.now() + Math.random();
    const actions = [...(options?.actions ?? []), ...(options?.action ? [options.action] : [])];
    setItems((all) => [...all, { id, kind, text, actions, durationMs: options?.durationMs ?? DURATION_MS }]);
  }, []);

  const api = useMemo<ToastApi>(
    () => ({ info: (text, options) => push("info", text, options), error: (text) => push("error", text) }),
    [push],
  );

  return (
    <ToastContext.Provider value={api}>
      {children}
      {/* Top center, over the screen's title line: never over a composer, a send button or the sidebar's foot. */}
      <div className="toasts" role="status" aria-live="polite">
        {items.map((item) => (
          <Toast key={item.id} item={item} onDismiss={() => dismiss(item.id)} />
        ))}
      </div>
    </ToastContext.Provider>
  );
}

/**
 * One toast. It waits while the pointer is on it or the keyboard is in it
 * (time to read it or reach "Deshacer"), then gets its full time again.
 */
function Toast({ item, onDismiss }: { item: ToastItem; onDismiss: () => void }) {
  const t = useT();
  const [held, setHeld] = useState({ hover: false, focus: false });
  const paused = held.hover || held.focus;
  const close = useRef(onDismiss);
  useEffect(() => {
    close.current = onDismiss;
  }, [onDismiss]);
  useEffect(() => {
    if (paused) return;
    const timer = setTimeout(() => close.current(), item.durationMs);
    return () => clearTimeout(timer);
  }, [paused, item.durationMs]);

  return (
    <div
      className={`toast toast--${item.kind}`}
      onMouseEnter={() => setHeld((h) => ({ ...h, hover: true }))}
      onMouseLeave={() => setHeld((h) => ({ ...h, hover: false }))}
      onFocus={() => setHeld((h) => ({ ...h, focus: true }))}
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setHeld((h) => ({ ...h, focus: false }));
      }}
    >
      <span className="toast__text">{item.text}</span>
      {item.actions.map((action) => (
        <button
          key={action.label}
          className="toast__action"
          onClick={() => {
            onDismiss();
            action.onClick();
          }}
        >
          {action.label}
        </button>
      ))}
      <button className="toast__close" aria-label={t("shell.dismiss")} onClick={onDismiss}>
        ×
      </button>
    </div>
  );
}

export function useToast(): ToastApi {
  const toast = useContext(ToastContext);
  if (!toast) throw new Error("useToast must be used inside <ToastProvider>");
  return toast;
}
