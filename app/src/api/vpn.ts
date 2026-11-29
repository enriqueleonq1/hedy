// Accounts that only work through a VPN (docs/decisions.md §63): the VPN as
// the backend sees it, polled while the window is visible, and which of a
// task's accounts ask for one. Hedy never runs a VPN; it only looks.

import { useQuery } from "@tanstack/react-query";

import { useApi } from "./context";
import type { Account, Project, Task } from "./types";

export const VPN_KEY = ["vpn"] as const;

/** How often the VPN is asked about: soon enough to see it come and go. */
const POLL_MS = 3000;

/** The VPN right now; polled every few seconds, only while the window is visible. */
export function useVpnStatus() {
  const api = useApi();
  return useQuery({
    queryKey: VPN_KEY,
    queryFn: () => api.vpnStatus(),
    refetchInterval: POLL_MS,
    refetchIntervalInBackground: false,
  });
}

/** A new task's accounts: the project's own, then each phase's. */
export function projectAccounts(project: Project | undefined, main: string | null): string[] {
  const phases = project ? Object.values(project.phases).map((p) => p?.account) : [];
  return unique([main ?? project?.account ?? null, ...phases]);
}

/** An open task's accounts: its own, then each stage's. */
export function taskAccounts(task: Task): string[] {
  return unique([task.account, ...task.stages.map((s) => s.account)]);
}

/**
 * What a message to these accounts needs: `null` when none asks for a VPN;
 * else the one that asks (the main one when it does), and whether the task
 * mixes accounts so that another one's VPN carries all of it.
 */
export function vpnNeed(
  ids: string[],
  accounts: Account[],
  main: string | null,
): { asking: Account; others: number; wholeTask: boolean } | null {
  const marked = ids.map((id) => accounts.find((a) => a.id === id)).filter((a): a is Account => !!a?.vpnRequired);
  const asking = marked.find((a) => a.id === main) ?? marked[0];
  if (!asking) return null;
  return { asking, others: marked.length - 1, wholeTask: ids.length > 1 && asking.id !== main };
}

function unique(ids: (string | null | undefined)[]): string[] {
  return [...new Set(ids.filter((id): id is string => !!id))];
}
