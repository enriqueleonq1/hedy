import { useEffect, useRef, useState } from "react";
import { FitAddon } from "@xterm/addon-fit";
import { SearchAddon } from "@xterm/addon-search";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { Terminal, type IDisposable } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";

import type { CodeCopy } from "../../api/codeTypes";
import { useApi } from "../../api/context";
import type { TerminalEvent, TerminalRequest } from "../../api/types";
import { useFileNavigator } from "../../files/navigator";
import { useT } from "../../i18n";
import { useThemeTokens } from "../../theme/ThemeProvider";
import { terminalTheme } from "../../theme/tokens";
import { findFileLinks, openableUrl } from "./links";
import { TerminalSearch } from "./TerminalSearch";

function decode(base64: string): Uint8Array {
  return Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
}

interface TerminalViewProps {
  request: TerminalRequest;
  /** Typed into the shell once it opens, as if the user had (a dev server's command). */
  input?: string;
  /** Kept by the app with the process, so a reloaded window shows this terminal again. */
  meta?: string;
  /** A process already running in the app: show it (its recent output first) instead of starting one. */
  attach?: number;
  /** The copy its files belong to: `src/x.rs:12` in the output opens in the code view. */
  copy?: CodeCopy;
  active: boolean;
  /**
   * Changes each time this terminal should take the keyboard (opened, or its tab
   * chosen with the pointer); 0 when not asked, so arrow keys between tabs keep
   * the focus on the tabs.
   */
  focusToken?: number;
  onExit: (code: number | null) => void;
}

/** One xterm.js instance bound to one backend PTY for its whole lifetime. */
export function TerminalView({
  request,
  input: typed,
  meta,
  attach,
  copy,
  active,
  focusToken = 0,
  onExit,
}: TerminalViewProps) {
  const api = useApi();
  const nav = useFileNavigator();
  const theme = useThemeTokens();
  const host = useRef<HTMLDivElement>(null);
  const term = useRef<Terminal | null>(null);
  const fit = useRef<FitAddon | null>(null);
  const [search, setSearch] = useState<SearchAddon | null>(null);
  const [searching, setSearching] = useState(false);
  const t = useT();
  const onExitRef = useRef(onExit);
  const tRef = useRef(t);
  const navRef = useRef(nav);
  useEffect(() => {
    onExitRef.current = onExit;
    tRef.current = t;
    navRef.current = nav;
  });

  useEffect(() => {
    const element = host.current;
    if (!element) return;
    const xterm = new Terminal({
      fontFamily: "'Geist Mono Variable', monospace",
      fontSize: 13,
      cursorBlink: true,
      theme: terminalTheme(theme),
      allowProposedApi: false,
    });
    const fitAddon = new FitAddon();
    const searchAddon = new SearchAddon();
    xterm.loadAddon(fitAddon);
    xterm.loadAddon(searchAddon);
    // Web pages open in the browser, only https or a local dev server (as the app allows).
    xterm.loadAddon(
      new WebLinksAddon((_event, uri) => {
        if (openableUrl(uri)) void api.openLink(uri).catch(() => {});
      }),
    );
    // Ctrl/⌘ F finds in the output instead of reaching the shell.
    xterm.attachCustomKeyEventHandler((e) => {
      const mod = e.ctrlKey || e.metaKey;
      if (e.type === "keydown" && mod && !e.altKey && !e.shiftKey && e.key.toLowerCase() === "f") {
        e.preventDefault();
        setSearching(true);
        return false;
      }
      return true;
    });
    // `src/foo.rs:12` opens in the code view, inside the terminal's copy.
    const root = request.kind === "shell" || request.kind === "run" ? request.path : null;
    const fileLinks: IDisposable | null = copy
      ? xterm.registerLinkProvider({
          provideLinks(y, callback) {
            const text = xterm.buffer.active.getLine(y - 1)?.translateToString(true) ?? "";
            const links = findFileLinks(text, root).map((link) => ({
              text: link.text,
              range: { start: { x: link.index + 1, y }, end: { x: link.index + link.text.length, y } },
              activate: () => navRef.current.open({ copy, path: link.path, line: link.line, view: "file" }),
            }));
            callback(links.length ? links : undefined);
          },
        })
      : null;
    xterm.open(element);
    term.current = xterm;
    fit.current = fitAddon;
    setSearch(searchAddon);

    let id: number | null = null;
    let disposed = false;
    const onEvent = (event: TerminalEvent) => {
      if (event.event === "data") {
        xterm.write(decode(event.data));
      } else {
        const exited = tRef.current("shell.processExited");
        const code = event.code === null ? "" : ` · ${tRef.current("shell.exitCode", { code: event.code })}`;
        xterm.write(`\r\n\x1b[2m[${exited}${code}]\x1b[0m\r\n`);
        onExitRef.current(event.code);
      }
    };
    // Deferred so React's StrictMode double mount never starts two processes
    // (a duplicated login would open the browser twice).
    const start = setTimeout(async () => {
      fitAddon.fit();
      try {
        let opened: number;
        if (attach !== undefined) {
          // The window reloaded while it ran: its recent output, then the rest.
          await api.terminalAttach(attach, onEvent);
          opened = attach;
        } else {
          opened = await api.terminalOpen(request, { cols: xterm.cols, rows: xterm.rows }, onEvent, meta);
        }
        if (disposed) {
          void api.terminalClose(opened);
          return;
        }
        id = opened;
        if (attach !== undefined) void api.terminalResize(opened, { cols: xterm.cols, rows: xterm.rows }).catch(() => {});
        else if (typed) void api.terminalWrite(opened, `${typed}\r`);
      } catch (error) {
        xterm.write(`\x1b[31m${String(error)}\x1b[0m\r\n`);
        onExitRef.current(null);
      }
    }, 0);

    const input = xterm.onData((data) => id !== null && void api.terminalWrite(id, data));
    const resize = xterm.onResize(({ cols, rows }) => id !== null && void api.terminalResize(id, { cols, rows }));
    const observer = new ResizeObserver(() => element.offsetParent && fitAddon.fit());
    observer.observe(element);

    return () => {
      disposed = true;
      clearTimeout(start);
      observer.disconnect();
      input.dispose();
      resize.dispose();
      fileLinks?.dispose();
      xterm.dispose();
      if (id !== null) void api.terminalClose(id);
    };
    // The session is bound to its first request; theme changes are applied below.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [api]);

  useEffect(() => {
    if (term.current) term.current.options.theme = terminalTheme(theme);
  }, [theme]);

  useEffect(() => {
    if (active) fit.current?.fit();
  }, [active]);

  useEffect(() => {
    if (active && focusToken) term.current?.focus();
  }, [active, focusToken]);

  const closeSearch = () => {
    search?.clearDecorations();
    term.current?.clearSelection();
    setSearching(false);
    term.current?.focus();
  };

  return (
    <div className="terminal-host" hidden={!active}>
      <div ref={host} className="terminal-view" />
      {searching && search && <TerminalSearch addon={search} onClose={closeSearch} />}
    </div>
  );
}
