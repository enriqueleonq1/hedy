import { findFileLinks, openableUrl } from "./links";

describe("terminal links", () => {
  it("opens only https pages and local dev servers", () => {
    expect(openableUrl("https://example.com/a?b=1")).toBe(true);
    expect(openableUrl("http://localhost:5173/")).toBe(true);
    expect(openableUrl("http://127.0.0.1")).toBe(true);
    expect(openableUrl("http://example.com/")).toBe(false);
    expect(openableUrl("http://localhost.evil.com/")).toBe(false);
    expect(openableUrl("file:///etc/passwd")).toBe(false);
    expect(openableUrl("javascript:alert(1)")).toBe(false);
  });

  it("finds `path:line` inside the folder", () => {
    const links = findFileLinks("error at src/main.rs:12:5 and ./app/x.ts:3, Cargo.toml:1", "/code/hedy");
    expect(links.map(({ path, line }) => [path, line])).toEqual([
      ["src/main.rs", 12],
      ["app/x.ts", 3],
      ["Cargo.toml", 1],
    ]);
    expect(links[0]).toMatchObject({ index: 9, text: "src/main.rs:12:5" });
  });

  it("keeps absolute paths only inside the folder, and never climbs out of it", () => {
    expect(findFileLinks("/code/hedy/src/a.rs:4", "/code/hedy").map((l) => l.path)).toEqual(["src/a.rs"]);
    expect(findFileLinks("/etc/hosts.conf:4", "/code/hedy")).toEqual([]);
    expect(findFileLinks("/code/hedy/src/a.rs:4", null)).toEqual([]);
    expect(findFileLinks("../secret/a.rs:4 src/../../b.rs:2", "/code/hedy")).toEqual([]);
    expect(findFileLinks("http://localhost:5173/ https://x.dev:443/a.js:3 v1.2:3", "/code/hedy")).toEqual([]);
  });
});
