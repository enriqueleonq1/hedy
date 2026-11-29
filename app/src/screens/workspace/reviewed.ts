import { useCallback, useState } from "react";

import type { FileDiff } from "../../api/types";

/** A file's version as seen: when the agent changes it again, it differs. */
export function fileVersion(file: FileDiff): string {
  const lines = file.hunks.reduce((n, h) => n + h.lines.length, 0);
  const text = file.hunks.map((h) => h.header).join("|");
  return `${file.path}\u0000${file.additions}:${file.deletions}:${lines}:${text}`;
}

const key = (taskId: string) => `hedy.lastLook.${taskId}`;

function load(taskId: string): Set<string> | null {
  try {
    const raw = localStorage.getItem(key(taskId));
    const list: unknown = raw ? JSON.parse(raw) : null;
    return Array.isArray(list) ? new Set(list.filter((v): v is string => typeof v === "string")) : null;
  } catch {
    return null;
  }
}

/**
 * The task's files as they were when you last sent the AI your comments, so
 * a new round shows what it changed since. Local to this window (a
 * convenience), kept per task in the browser storage when it is available.
 */
export function useLastLook(taskId: string) {
  const [state, setState] = useState(() => ({ taskId, seen: load(taskId) }));
  const seen = state.taskId === taskId ? state.seen : load(taskId);

  const remember = useCallback(
    (files: FileDiff[]) => {
      const next = new Set(files.map(fileVersion));
      setState({ taskId, seen: next });
      try {
        localStorage.setItem(key(taskId), JSON.stringify([...next]));
      } catch {
        // Only a convenience: it still works for this session.
      }
    },
    [taskId],
  );

  /** Whether `file` changed since the last look; `null` before any look. */
  const changedSince = useCallback((file: FileDiff) => (seen ? !seen.has(fileVersion(file)) : null), [seen]);
  return { changedSince, remember, hasLook: seen !== null };
}
