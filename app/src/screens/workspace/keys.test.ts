import { combo } from "./keys";

describe("combo", () => {
  it("joins the key names with + and writes Shift in the user's language", () => {
    expect(combo(["Mod", "Shift", "G"], "Mayús", false)).toBe("Ctrl+Mayús+G");
    expect(combo(["Shift", "Enter"], "Shift", false)).toBe("Shift+Enter");
    expect(combo(["Mod", "Enter"], "Mayús", false)).toBe("Ctrl+Enter");
  });

  it("uses the symbols on a Mac, side by side", () => {
    expect(combo(["Mod", "Shift", "G"], "Mayús", true)).toBe("⌘⇧G");
    expect(combo(["Mod", "Enter"], "Mayús", true)).toBe("⌘⏎");
  });
});
