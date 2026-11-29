import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import type { SearchAddon } from "@xterm/addon-search";

import { useT } from "../../i18n";
import { CloseIcon } from "../../screens/workspace/icons";

function Chevron({ up }: { up?: boolean }) {
  return (
    <svg
      className="icon"
      width={14}
      height={14}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2.2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
      focusable={false}
    >
      <path d={up ? "M6 15l6-6 6 6" : "M6 9l6 6 6-6"} />
    </svg>
  );
}

interface TerminalSearchProps {
  addon: SearchAddon;
  /** Esc or ×: the terminal takes the keyboard back. */
  onClose: () => void;
}

/** Find in a terminal's output (Ctrl/⌘ F): next, previous, match case. */
export function TerminalSearch({ addon, onClose }: TerminalSearchProps) {
  const t = useT();
  const input = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  const [caseSensitive, setCaseSensitive] = useState(false);
  const [found, setFound] = useState<boolean | null>(null);

  useEffect(() => input.current?.focus(), []);

  const find = (direction: "next" | "previous", term = query, matchCase = caseSensitive, incremental = false) => {
    if (!term) {
      addon.clearDecorations();
      setFound(null);
      return;
    }
    const options = { caseSensitive: matchCase, incremental };
    setFound(direction === "next" ? addon.findNext(term, options) : addon.findPrevious(term, options));
  };

  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if (e.key === "Enter") {
      e.preventDefault();
      find(e.shiftKey ? "previous" : "next");
    }
  };

  return (
    <div className="terminal-search" role="search" aria-label={t("shell.termSearch.label")}>
      <input
        ref={input}
        className="terminal-search__input"
        type="text"
        value={query}
        placeholder={t("shell.termSearch.placeholder")}
        aria-label={t("shell.termSearch.label")}
        aria-invalid={found === false}
        onChange={(e) => {
          setQuery(e.target.value);
          find("next", e.target.value, caseSensitive, true);
        }}
        onKeyDown={onKeyDown}
      />
      {found === false && (
        <span className="terminal-search__none" role="status">
          {t("shell.termSearch.none")}
        </span>
      )}
      <button
        type="button"
        className="terminal-search__btn"
        aria-pressed={caseSensitive}
        aria-label={t("shell.termSearch.caseSensitive")}
        title={t("shell.termSearch.caseSensitive")}
        onClick={() => {
          setCaseSensitive(!caseSensitive);
          find("next", query, !caseSensitive, true);
        }}
      >
        Aa
      </button>
      <button
        type="button"
        className="terminal-search__btn"
        aria-label={t("shell.termSearch.previous")}
        title={t("shell.termSearch.previous")}
        onClick={() => find("previous")}
      >
        <Chevron up />
      </button>
      <button
        type="button"
        className="terminal-search__btn"
        aria-label={t("shell.termSearch.next")}
        title={t("shell.termSearch.next")}
        onClick={() => find("next")}
      >
        <Chevron />
      </button>
      <button
        type="button"
        className="terminal-search__btn"
        aria-label={t("shell.termSearch.close")}
        title={t("shell.termSearch.close")}
        onClick={onClose}
      >
        <CloseIcon />
      </button>
    </div>
  );
}
