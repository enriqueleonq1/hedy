import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

import { ApiProvider } from "../../api/context";
import { MockApi } from "../../api/MockApi";
import type { TerminalEvent } from "../../api/types";
import { FileNavigatorProvider, type NavigatorTarget } from "../../files/navigator";
import { I18nProvider } from "../../i18n";
import { TerminalPanel } from "./TerminalPanel";
import { TerminalProvider } from "./TerminalProvider";
import { TerminalView } from "./TerminalView";

// xterm needs a real canvas: a stand-in that keeps what the view hands it (the key
// handler, the link provider, the addons) so the tests can play the terminal's part.
interface FakeLink {
  text: string;
  activate(event: MouseEvent, text: string): void;
}
const fake = vi.hoisted(() => ({
  keyHandler: null as ((e: KeyboardEvent) => boolean) | null,
  linkProvider: null as { provideLinks(y: number, cb: (links: FakeLink[] | undefined) => void): void } | null,
  lines: [] as string[],
  written: [] as string[],
  focused: 0,
  webLink: null as ((event: MouseEvent, uri: string) => void) | null,
  found: true,
  searches: [] as { dir: string; term: string; options: Record<string, unknown> }[],
  cleared: 0,
}));

vi.mock("@xterm/xterm", () => ({
  Terminal: class {
    cols = 80;
    rows = 24;
    options: Record<string, unknown> = {};
    buffer = {
      active: { getLine: (y: number) => ({ translateToString: () => fake.lines[y] ?? "" }) },
    };
    loadAddon() {}
    attachCustomKeyEventHandler(handler: (e: KeyboardEvent) => boolean) {
      fake.keyHandler = handler;
    }
    registerLinkProvider(provider: typeof fake.linkProvider) {
      fake.linkProvider = provider;
      return { dispose() {} };
    }
    open() {}
    write(data: string | Uint8Array) {
      fake.written.push(typeof data === "string" ? data : new TextDecoder().decode(data));
    }
    onData() {
      return { dispose() {} };
    }
    onResize() {
      return { dispose() {} };
    }
    clearSelection() {}
    focus() {
      fake.focused++;
    }
    dispose() {}
  },
}));
vi.mock("@xterm/addon-fit", () => ({ FitAddon: class { fit() {} } }));
vi.mock("@xterm/addon-web-links", () => ({
  WebLinksAddon: class {
    constructor(handler: (event: MouseEvent, uri: string) => void) {
      fake.webLink = handler;
    }
    dispose() {}
  },
}));
vi.mock("@xterm/addon-search", () => ({
  SearchAddon: class {
    findNext(term: string, options: Record<string, unknown>) {
      fake.searches.push({ dir: "next", term, options });
      return fake.found;
    }
    findPrevious(term: string, options: Record<string, unknown>) {
      fake.searches.push({ dir: "previous", term, options });
      return fake.found;
    }
    clearDecorations() {
      fake.cleared++;
    }
  },
}));

beforeAll(() => {
  globalThis.ResizeObserver ??= class {
    observe() {}
    disconnect() {}
    unobserve() {}
  } as unknown as typeof ResizeObserver;
});

beforeEach(() => {
  sessionStorage.clear();
  Object.assign(fake, { keyHandler: null, linkProvider: null, lines: [], written: [], focused: 0, webLink: null, found: true, searches: [], cleared: 0 });
});

function renderView(api: MockApi, onOpen?: (target: NavigatorTarget) => void) {
  return render(
    <ApiProvider api={api}>
      <I18nProvider setting="es">
        <FileNavigatorProvider onOpen={onOpen}>
          <TerminalView
            request={{ kind: "shell", path: "/code/hedy" }}
            copy={{ kind: "folder", project: "/code/hedy" }}
            active
            onExit={() => {}}
          />
        </FileNavigatorProvider>
      </I18nProvider>
    </ApiProvider>,
  );
}

function pressCtrlF(): boolean {
  const event = new KeyboardEvent("keydown", { key: "f", ctrlKey: true, cancelable: true });
  let passed = true;
  act(() => {
    passed = fake.keyHandler?.(event) ?? true;
  });
  return passed;
}

describe("terminal search", () => {
  it("opens with Ctrl+F, finds next and previous, matches case, and Esc gives the keyboard back", async () => {
    const user = userEvent.setup();
    renderView(new MockApi());
    await waitFor(() => expect(fake.keyHandler).not.toBeNull());
    // Other keys reach the shell.
    expect(fake.keyHandler?.(new KeyboardEvent("keydown", { key: "a", ctrlKey: true }))).toBe(true);
    expect(screen.queryByRole("search")).toBeNull();

    expect(pressCtrlF()).toBe(false);
    const box = screen.getByRole("textbox", { name: "Buscar en la terminal" });
    expect(box).toHaveFocus();

    await user.type(box, "vite");
    expect(fake.searches.at(-1)).toEqual({ dir: "next", term: "vite", options: { caseSensitive: false, incremental: true } });
    await user.keyboard("{Enter}");
    expect(fake.searches.at(-1)).toEqual({ dir: "next", term: "vite", options: { caseSensitive: false, incremental: false } });
    await user.keyboard("{Shift>}{Enter}{/Shift}");
    expect(fake.searches.at(-1)?.dir).toBe("previous");
    await user.click(screen.getByRole("button", { name: "Anterior (Mayús+Intro)" }));
    expect(fake.searches.at(-1)?.dir).toBe("previous");
    await user.click(screen.getByRole("button", { name: "Siguiente (Intro)" }));
    expect(fake.searches.at(-1)?.dir).toBe("next");

    const matchCase = screen.getByRole("button", { name: "Distinguir mayúsculas" });
    await user.click(matchCase);
    expect(matchCase).toHaveAttribute("aria-pressed", "true");
    expect(fake.searches.at(-1)?.options).toMatchObject({ caseSensitive: true });

    fake.found = false;
    await user.type(box, "x");
    expect(screen.getByRole("status")).toHaveTextContent("Sin resultados");
    expect(box).toHaveAttribute("aria-invalid", "true");

    const focusedBefore = fake.focused;
    box.focus();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("search")).toBeNull();
    expect(fake.cleared).toBeGreaterThan(0);
    expect(fake.focused).toBe(focusedBefore + 1);
  });

  it("closes from its × as well", async () => {
    const user = userEvent.setup();
    renderView(new MockApi());
    await waitFor(() => expect(fake.keyHandler).not.toBeNull());
    pressCtrlF();
    await user.click(screen.getByRole("button", { name: "Cerrar la búsqueda (Esc)" }));
    expect(screen.queryByRole("search")).toBeNull();
  });
});

describe("terminal links", () => {
  it("opens https pages and local dev servers through the app, nothing else", async () => {
    const api = new MockApi();
    const openLink = vi.spyOn(api, "openLink");
    renderView(api);
    await waitFor(() => expect(fake.webLink).not.toBeNull());
    const click = new MouseEvent("click");
    fake.webLink?.(click, "https://vite.dev/guide/");
    fake.webLink?.(click, "http://localhost:5173/");
    fake.webLink?.(click, "http://example.com/");
    fake.webLink?.(click, "http://localhost.evil.com/");
    expect(openLink.mock.calls).toEqual([["https://vite.dev/guide/"], ["http://localhost:5173/"]]);
  });

  it("opens `path:line` in the code view of the terminal's copy", async () => {
    const opened: NavigatorTarget[] = [];
    renderView(new MockApi(), (target) => opened.push(target));
    await waitFor(() => expect(fake.linkProvider).not.toBeNull());
    fake.lines = ["  --> src/billing/taxes.rs:42:9   see https://x.dev:443/a.js:3 and ../etc/passwd:1"];
    let links: FakeLink[] | undefined;
    fake.linkProvider?.provideLinks(1, (found) => (links = found));
    expect(links?.map((l) => l.text)).toEqual(["src/billing/taxes.rs:42:9"]);
    act(() => links?.[0]?.activate(new MouseEvent("click"), links[0].text));
    expect(opened).toEqual([
      { copy: { kind: "folder", project: "/code/hedy" }, path: "src/billing/taxes.rs", line: 42, view: "file" },
    ]);
  });
});

describe("terminal sessions after a reload", () => {
  it("shows the terminals still running as tabs again, with their output, without starting new ones", async () => {
    const api = new MockApi();
    // A terminal the previous page opened, still running in the app.
    const meta = JSON.stringify({ title: "Terminal · hedy", request: { kind: "shell", path: "/code/hedy" } });
    const id = await api.terminalOpen({ kind: "shell", path: "/code/hedy" }, { cols: 80, rows: 24 }, () => {}, meta);
    await api.terminalWrite(id, "ls\r");
    // An embedded one (no tab) is not offered again.
    await api.terminalOpen({ kind: "shell", path: "/code/other" }, { cols: 80, rows: 24 }, () => {});
    const open = vi.spyOn(api, "terminalOpen");
    const attach = vi.spyOn(api, "terminalAttach");
    // The panel was open before the reload: it opens again.
    sessionStorage.setItem("hedy.terminal.open", "1");

    render(
      <ApiProvider api={api}>
        <QueryClientProvider client={new QueryClient()}>
          <I18nProvider setting="es">
            <TerminalProvider>
              <TerminalPanel />
            </TerminalProvider>
          </I18nProvider>
        </QueryClientProvider>
      </ApiProvider>,
    );
    expect(await screen.findByRole("tab", { name: "Terminal · hedy" })).toBeInTheDocument();
    expect(screen.getAllByRole("tab")).toHaveLength(1);
    await waitFor(() => expect(attach).toHaveBeenCalledWith(id, expect.any(Function)));
    expect(open).not.toHaveBeenCalled();
    await waitFor(() => expect(fake.written.join("")).toContain("demo: ls"));
  });
});

describe("demo terminal", () => {
  it("echoes what is typed and answers each line", async () => {
    const api = new MockApi();
    const events: TerminalEvent[] = [];
    const id = await api.terminalOpen({ kind: "shell", path: null }, { cols: 80, rows: 24 }, (e) => events.push(e));
    await api.terminalWrite(id, "hola\x7fa\r");
    const text = events.map((e) => (e.event === "data" ? new TextDecoder().decode(Uint8Array.from(atob(e.data), (c) => c.charCodeAt(0))) : "")).join("");
    expect(text).toContain("hola\b \ba");
    expect(text).toContain("demo: hola");
  });
});
