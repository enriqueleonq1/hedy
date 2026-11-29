// Fuzzy matching for the command palette.
//
// `fuzzyScore` ranks commands: every word of the query must match, as a
// substring (best at the start of a word), as the words' initials or, failing
// that, as letters in order close together (never scattered over the label).
// `fuzzyMatch` and `fuzzyPath` also say which characters matched (to
// highlight them) and rank like VS Code's quick open: a match in the file name
// beats one spread over the path, consecutive letters and starts of words
// (`/`, `_`, `-`, `.`, camelCase) count more, gaps count less. Accents and case
// do not count.

/** Lowercase, without accents ("Sesión" → "sesion"). */
export function fold(text: string): string {
  return text.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();
}

/**
 * `fold`, character by character, so indices keep pointing at the same
 * characters of `text` (highlights are drawn on the original).
 */
export function foldEach(text: string): string {
  // eslint-disable-next-line no-control-regex
  if (!/[^\x00-\x7f]/.test(text)) return text.toLowerCase();
  let out = "";
  for (let i = 0; i < text.length; i++) out += (text[i] ?? "").normalize("NFD").charAt(0).toLowerCase();
  return out;
}

/** The first letter of each word ("nueva tarea en hedy" → "nteh"). */
function initials(text: string): string {
  let out = "";
  for (let i = 0; i < text.length; i++) {
    const ch = text[i] ?? "";
    if (/[a-z0-9]/.test(ch) && (i === 0 || !/[a-z0-9]/.test(text[i - 1] ?? ""))) out += ch;
  }
  return out;
}

/**
 * The tightest run of `word`'s letters in order in `text`: where it starts and
 * how many letters it skips. `null` when they are not all there.
 */
function tightest(word: string, text: string): { start: number; gaps: number } | null {
  let best: { start: number; gaps: number } | null = null;
  for (let start = text.indexOf(word.charAt(0)); start >= 0; start = text.indexOf(word.charAt(0), start + 1)) {
    let pos = start;
    let gaps = 0;
    for (let i = 1; i < word.length && pos >= 0; i++) {
      const next = text.indexOf(word.charAt(i), pos + 1);
      if (next >= 0) gaps += next - pos - 1;
      pos = next;
    }
    if (pos < 0) break;
    if (!best || gaps < best.gaps) best = { start, gaps };
  }
  return best;
}

function wordScore(word: string, text: string): number | null {
  const at = text.indexOf(word);
  if (at >= 0) {
    const boundary = at === 0 || !/[a-z0-9]/.test(text[at - 1] ?? "");
    return 100 + (boundary ? 50 : 0) - Math.min(at, 40) * 0.5;
  }
  // The words' initials ("nt" → "Nueva tarea").
  if (word.length > 1 && initials(text).includes(word)) return 80;
  // Letters in order only when close together (a typo, a letter left out):
  // letters picked here and there across the label are not a match.
  const run = tightest(word, text);
  if (!run || run.gaps > Math.max(2, word.length)) return null;
  return Math.max(1, 60 - run.gaps * 2 - Math.min(run.start, 40) * 0.5);
}

/** Higher is better; `null` when the query does not match. An empty query matches everything with 0. */
export function fuzzyScore(query: string, text: string): number | null {
  const words = fold(query).trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return 0;
  const haystack = fold(text);
  let total = 0;
  for (const word of words) {
    const score = wordScore(word, haystack);
    if (score === null) return null;
    total += score;
  }
  return total;
}

// ---------------------------------------------------------------- with positions

export interface FuzzyMatch {
  /** Higher is better. */
  score: number;
  /** Indices of the matched characters in the text, ascending. */
  positions: number[];
}

/** A text prepared once (folded), for matching it against many queries. */
export interface Prepared {
  text: string;
  folded: string;
}

export function prepare(text: string): Prepared {
  return { text, folded: foldEach(text) };
}

const SEPARATOR = /[\s/\\_\-.:()[\]{}]/;

/** The start of a word: the first character, after a separator, or a camelCase hump. */
function wordStart(text: string, i: number): boolean {
  if (i === 0) return true;
  const prev = text[i - 1] ?? "";
  if (SEPARATOR.test(prev)) return true;
  const ch = text[i] ?? "";
  return ch !== ch.toLowerCase() && prev === prev.toLowerCase() && /[a-z]/i.test(prev);
}

function scorePositions(text: string, positions: number[]): number {
  let score = 0;
  let prev = -2;
  let run = 0;
  for (const p of positions) {
    score += 1;
    if (wordStart(text, p)) score += 6;
    if (p === prev + 1) {
      // A longer run is worth more: "sion" in "Sesión" beats "s…ion".
      run += 1;
      score += 4 + 2 * run;
    } else {
      run = 0;
      if (prev >= 0) score -= 3 + Math.min(p - prev - 1, 6) * 0.5;
    }
    prev = p;
  }
  const first = positions[0] ?? 0;
  if (first === 0) score += 2;
  else score -= Math.min(first, 20) * 0.1;
  // Shorter texts first among equals.
  return score - text.length * 0.02;
}

function range(start: number, length: number): number[] {
  return Array.from({ length }, (_, i) => start + i);
}

/** Candidate alignments of `query` (folded, no spaces) in `p`; the best scored one wins. */
function align(query: string, p: Prepared): number[] | null {
  const { text, folded } = p;
  if (query.length > folded.length) return null;
  const candidates: number[][] = [];

  // A run of consecutive letters, preferably at the start of a word.
  let at = folded.indexOf(query);
  if (at >= 0) {
    let best = at;
    while (at >= 0) {
      if (wordStart(text, at)) {
        best = at;
        break;
      }
      at = folded.indexOf(query, at + 1);
    }
    candidates.push(range(best, query.length));
  }

  // Letters in order, then tightened from the end (the shortest window).
  let pos = -1;
  for (const ch of query) {
    pos = folded.indexOf(ch, pos + 1);
    if (pos < 0) return candidates[0] ?? null;
  }
  const tight: number[] = [];
  let back = pos + 1;
  for (let q = query.length - 1; q >= 0; q--) {
    back = folded.lastIndexOf(query.charAt(q), back - 1);
    tight.unshift(back);
  }
  candidates.push(tight);

  // Starts of words first ("fip" → facturas/impuestos.py), the next letter otherwise.
  const starts: number[] = [];
  pos = -1;
  for (let q = 0; q < query.length; q++) {
    const ch = query.charAt(q);
    let next = folded.indexOf(ch, pos + 1);
    if (next < 0) {
      starts.length = 0;
      break;
    }
    // Continue a run if the previous letter matched right before.
    if (!(starts.length && next === pos + 1)) {
      let probe = next;
      while (probe >= 0 && !wordStart(text, probe)) probe = folded.indexOf(ch, probe + 1);
      // Only jump to a word start if the rest of the query still fits after it.
      if (probe >= 0 && fits(query, q + 1, folded, probe)) next = probe;
    }
    starts.push(next);
    pos = next;
  }
  if (starts.length === query.length) candidates.push(starts);

  let best: number[] | null = null;
  let bestScore = -Infinity;
  for (const c of candidates) {
    const s = scorePositions(text, c);
    if (s > bestScore) {
      bestScore = s;
      best = c;
    }
  }
  return best;
}

function fits(query: string, from: number, folded: string, after: number): boolean {
  let pos = after;
  for (let q = from; q < query.length; q++) {
    pos = folded.indexOf(query.charAt(q), pos + 1);
    if (pos < 0) return false;
  }
  return true;
}

function pieces(query: string): string[] {
  return foldEach(query).trim().split(/\s+/).filter(Boolean);
}

function merge(a: number[], b: number[]): number[] {
  return [...new Set([...a, ...b])].sort((x, y) => x - y);
}

/**
 * Matches `query` against a label: every space-separated piece must match, its
 * letters in order. `null` when it does not; an empty query matches with 0.
 */
export function fuzzyMatch(query: string, text: string | Prepared): FuzzyMatch | null {
  const p = typeof text === "string" ? prepare(text) : text;
  const words = pieces(query);
  if (words.length === 0) return { score: 0, positions: [] };
  let score = 0;
  let positions: number[] = [];
  for (const word of words) {
    const found = align(word, p);
    if (!found) return null;
    score += scorePositions(p.text, found);
    positions = merge(positions, found);
  }
  return { score, positions };
}

/**
 * The hits worth marking in a command's label: runs of two or more letters and
 * starts of words. A lone letter in the middle of a word is noise to the eye.
 */
export function readableHits(text: string, positions: number[] | undefined): number[] | undefined {
  if (!positions?.length) return undefined;
  const set = new Set(positions);
  const kept = positions.filter((p) => set.has(p - 1) || set.has(p + 1) || wordStart(text, p));
  return kept.length ? kept : undefined;
}

/**
 * Matches `query` against a relative path, the file name first: a piece that
 * fits in the name scores well above one spread over the folders. A piece with
 * a `/` is matched against the whole path. Positions index the whole path.
 */
export function fuzzyPath(query: string, path: string | Prepared): FuzzyMatch | null {
  const p = typeof path === "string" ? prepare(path) : path;
  const words = pieces(query);
  if (words.length === 0) return { score: 0, positions: [] };
  const slash = p.text.lastIndexOf("/") + 1;
  const name: Prepared = { text: p.text.slice(slash), folded: p.folded.slice(slash) };
  let score = 0;
  let positions: number[] = [];
  for (const word of words) {
    const inName = word.includes("/") ? null : align(word, name);
    if (inName) {
      let s = scorePositions(name.text, inName) + 30;
      if (name.folded === word) s += 40;
      else if (name.folded.startsWith(word)) s += 20;
      score += s;
      positions = merge(
        positions,
        inName.map((i) => i + slash),
      );
      continue;
    }
    const inPath = align(word, p);
    if (!inPath) return null;
    score += scorePositions(p.text, inPath);
    positions = merge(positions, inPath);
  }
  return { score, positions };
}
