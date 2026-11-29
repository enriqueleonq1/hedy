import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";

import type { CodeCopy } from "../../api/codeTypes";
import { useOptionalApi } from "../../api/context";
import type { TerminalRequest, TerminalSessionInfo } from "../../api/types";

export interface TerminalSession {
  key: number;
  title: string;
  request: TerminalRequest;
  /** Typed into the shell once it opens. */
  input?: string;
  /** The copy its files belong to, so `src/x.rs:12` in its output opens in the code view. */
  copy?: CodeCopy;
  /** A process already running in the app (the window reloaded): attach to it, never start one. */
  attach?: number;
  running: boolean;
}

/** What the app keeps with a terminal so a reloaded window shows its tab again. */
export interface TerminalMeta {
  title: string;
  request: TerminalRequest;
  copy?: CodeCopy;
}

export function terminalMeta(session: TerminalSession): string {
  const meta: TerminalMeta = { title: session.title, request: session.request, copy: session.copy };
  return JSON.stringify(meta);
}

function restored(info: TerminalSessionInfo): Omit<TerminalSession, "key"> | null {
  try {
    const meta = JSON.parse(info.meta) as Partial<TerminalMeta>;
    if (typeof meta.title !== "string" || !meta.request || typeof meta.request.kind !== "string") return null;
    return { title: meta.title, request: meta.request, copy: meta.copy, attach: info.id, running: true };
  } catch {
    return null;
  }
}

interface TerminalsApi {
  sessions: TerminalSession[];
  activeKey: number | null;
  /**
   * Asks a terminal to take the keyboard: a new `seq` each time one is opened or
   * chosen with the pointer. Moving between tabs with the arrow keys clears it, so
   * the focus stays on the tabs.
   */
  focusRequest: { key: number; seq: number } | null;
  panelOpen: boolean;
  open(request: TerminalRequest, title: string, input?: string, copy?: CodeCopy): void;
  close(key: number): void;
  /** Shows a terminal; `focus` (the default) also moves the keyboard into it. */
  activate(key: number, focus?: boolean): void;
  markExited(key: number): void;
  setPanelOpen(open: boolean): void;
}

const TerminalsContext = createContext<TerminalsApi | null>(null);
let nextKey = 0;
let nextFocus = 0;

/** Whether the panel was open, so a reloaded window shows it as it was. */
const OPEN_KEY = "hedy.terminal.open";

function readOpen(): boolean {
  try {
    return sessionStorage.getItem(OPEN_KEY) === "1";
  } catch {
    return false;
  }
}

function writeOpen(open: boolean) {
  try {
    sessionStorage.setItem(OPEN_KEY, open ? "1" : "0");
  } catch {
    // Only a convenience.
  }
}

export function TerminalProvider({ children }: { children: ReactNode }) {
  const api = useOptionalApi();
  const [sessions, setSessions] = useState<TerminalSession[]>([]);
  const [activeKey, setActiveKey] = useState<number | null>(null);
  const [panelOpen, setPanelOpenState] = useState(false);
  const [focusRequest, setFocusRequest] = useState<{ key: number; seq: number } | null>(null);

  const setPanelOpen = useCallback((open: boolean) => {
    setPanelOpenState(open);
    writeOpen(open);
  }, []);

  // The window reloaded: its terminals kept running in the app; show their tabs again.
  useEffect(() => {
    if (!api) return;
    let live = true;
    api
      .terminalSessions()
      .then((list) => {
        const found = list.flatMap((info) => {
          const session = restored(info);
          return session ? [{ ...session, key: ++nextKey }] : [];
        });
        if (!live || found.length === 0) return;
        setSessions((all) => [...found.filter((f) => !all.some((s) => s.attach === f.attach)), ...all]);
        if (readOpen()) setPanelOpenState(true);
      })
      .catch(() => {
        // Nothing to show again.
      });
    return () => {
      live = false;
    };
  }, [api]);

  const open = useCallback(
    (request: TerminalRequest, title: string, input?: string, copy?: CodeCopy) => {
      const key = ++nextKey;
      setSessions((all) => [...all, { key, title, request, input, copy, running: true }]);
      setActiveKey(key);
      setFocusRequest({ key, seq: ++nextFocus });
      setPanelOpen(true);
    },
    [setPanelOpen],
  );

  const activate = useCallback((key: number, focus = true) => {
    setActiveKey(key);
    setFocusRequest(focus ? { key, seq: ++nextFocus } : null);
  }, []);

  const close = useCallback((key: number) => {
    setSessions((all) => all.filter((s) => s.key !== key));
  }, []);

  const markExited = useCallback((key: number) => {
    setSessions((all) => all.map((s) => (s.key === key ? { ...s, running: false } : s)));
  }, []);

  // Falls back to the newest session when the active one was closed.
  const effectiveActive = sessions.some((s) => s.key === activeKey) ? activeKey : (sessions.at(-1)?.key ?? null);

  const value = useMemo<TerminalsApi>(
    () => ({
      sessions,
      activeKey: effectiveActive,
      focusRequest,
      panelOpen: panelOpen && sessions.length > 0,
      open,
      close,
      activate,
      markExited,
      setPanelOpen,
    }),
    [sessions, effectiveActive, focusRequest, panelOpen, open, close, activate, markExited, setPanelOpen],
  );
  return <TerminalsContext.Provider value={value}>{children}</TerminalsContext.Provider>;
}

export function useTerminals(): TerminalsApi {
  const api = useContext(TerminalsContext);
  if (!api) throw new Error("useTerminals must be used inside <TerminalProvider>");
  return api;
}
