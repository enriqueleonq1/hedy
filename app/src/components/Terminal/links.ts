/**
 * Links in a terminal's output: web pages (https, or a local dev server, as the
 * app's `openLink` allows) and file paths like `src/foo.rs:12`.
 */

/** Whether a URL may be opened from the terminal: https, or a local dev server. */
export function openableUrl(uri: string): boolean {
  if (/\s/.test(uri)) return false;
  if (uri.startsWith("https://")) return true;
  return /^http:\/\/(localhost|127\.0\.0\.1)(:\d{1,5})?([/?#]|$)/.test(uri);
}

export interface FileLink {
  /** 0-based column where the link starts in the line. */
  index: number;
  /** As written in the output. */
  text: string;
  /** Relative to the terminal's folder, `/`-separated. */
  path: string;
  line: number;
}

// A path with an extension, then `:line` (and maybe `:column`). Never right after
// a word, a slash, a dot or a colon, so a URL's host or port does not match.
const FILE_LINK = /(?<![\w./~:-])(\/?(?:[\w.-]+\/)*[\w-][\w.-]*\.[A-Za-z][A-Za-z0-9]*):(\d+)(?::\d+)?/g;

/**
 * The file links in one line of output. Relative paths stay inside the folder
 * (no `..`); an absolute one only counts when it is inside `root`.
 */
export function findFileLinks(text: string, root: string | null): FileLink[] {
  const links: FileLink[] = [];
  for (const match of text.matchAll(FILE_LINK)) {
    let path = match[1] ?? "";
    if (path.startsWith("/")) {
      const base = root?.replace(/\/+$/, "");
      if (!base || !path.startsWith(`${base}/`)) continue;
      path = path.slice(base.length + 1);
    }
    path = path.replace(/^(\.\/)+/, "");
    if (!path || path.split("/").some((part) => part === ".." || part === "")) continue;
    const line = Number(match[2]);
    if (!Number.isSafeInteger(line) || line < 1) continue;
    links.push({ index: match.index, text: match[0], path, line });
  }
  return links;
}
