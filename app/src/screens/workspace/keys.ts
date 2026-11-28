// How the workspace writes a key combination, in one way everywhere: the
// symbols on a Mac ("⌘⇧G"), the key names joined by "+" elsewhere, with Shift
// in the user's language ("Ctrl+Mayús+G" in Spanish, "Ctrl+Shift+G" in English).

import { useT } from "../../i18n";
import { isMac } from "../../platform";

/** A key of a combination: "Mod" is Ctrl (⌘ on a Mac); any other is written as is. */
export type Key = "Mod" | "Shift" | "Enter" | "Tab" | (string & {});

/** Writes a combination: `combo(["Mod", "Shift", "G"], "Mayús", false)` → "Ctrl+Mayús+G". */
export function combo(keys: Key[], shift: string, mac = isMac()): string {
  const named = keys.map((key) => {
    if (key === "Mod") return mac ? "⌘" : "Ctrl";
    if (key === "Shift") return mac ? "⇧" : shift;
    if (key === "Enter") return mac ? "⏎" : "Enter";
    return key;
  });
  return named.join(mac ? "" : "+");
}

/** The combinations the workspace shows, written in the user's language. */
export function useKeys() {
  const t = useT();
  const shift = t("workspace.keys.shift");
  const write = (...keys: Key[]) => combo(keys, shift);
  return {
    /** Sends the composer. */
    enter: write("Enter"),
    /** A new line where Enter sends. */
    newline: write("Shift", "Enter"),
    /** Sends too; approves a plan with nothing written. */
    submit: write("Mod", "Enter"),
    /** The next mode of the composer. */
    shiftTab: write("Shift", "Tab"),
    combo: write,
  };
}
