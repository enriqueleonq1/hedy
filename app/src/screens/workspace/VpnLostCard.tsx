import { useState } from "react";

import { useAction } from "../../api/context";
import type { Account, Task } from "../../api/types";
import { useVpnStatus } from "../../api/vpn";
import { Button } from "../../components/ui/Button";
import { ShieldOffIcon } from "../../components/ui/icons";
import { useT } from "../../i18n";
import { listKeyFor, useSetQueue } from "../../tasks/hooks";
import { isOpen, type TimelineItem } from "../../tasks/timeline";
import "../../styles/vpn.css";

/**
 * The VPN a task needs went away and it stopped, having sent nothing
 * (docs/decisions.md §63). «Seguir con VPN» picks up where it left, once the
 * VPN is back; «Ver cambios» shows what it did until then.
 */
export function VpnLostCard({
  task,
  item,
  accounts,
  onReview,
}: {
  task: Task;
  item: Extract<TimelineItem, { type: "vpnLost" }>;
  accounts: Account[];
  /** Opens the side panel at the task's changes; unset where there is none. */
  onReview?: () => void;
}) {
  const t = useT();
  const vpn = useVpnStatus();
  const setQueue = useSetQueue();
  const [stillOff, setStillOff] = useState(false);
  const [checking, setChecking] = useState(false);
  const send = useAction((api, text: string) => api.queueMessage(task.id, text), {
    invalidate: [listKeyFor(task)],
    onSuccess: (left) => setQueue(task.id, left),
  });
  // Only the latest stop of an open task still offers to go on.
  const actionable = item.active && isOpen(task) && !task.live;
  const account = accounts.find((a) => a.id === item.account)?.name ?? item.account;
  const title = t("vpn.lost.title");

  async function resume() {
    // Asked again now: the last poll may be a few seconds old.
    setChecking(true);
    const fresh = (await vpn.refetch()).data ?? vpn.data;
    setChecking(false);
    if (fresh?.active) {
      setStillOff(false);
      send.mutate(t("vpn.lost.resumePrompt"));
    } else {
      setStillOff(true);
    }
  }

  return (
    <section className="vpn-card" aria-label={title}>
      <span className="vpn-card__icon">
        <ShieldOffIcon />
      </span>
      <div className="vpn-card__body">
        <h3>{title}</h3>
        <p>{t("vpn.lost.text", { account })}</p>
        {actionable && stillOff && (
          <p className="vpn-card__off" role="alert">
            {t("vpn.lost.stillOff")}
          </p>
        )}
        {actionable && (
          <div className="actions">
            <Button variant="primary" disabled={send.isPending || checking} onClick={() => void resume()}>
              {t("vpn.lost.resume")}
            </Button>
            {onReview && task.mode === "project" && <Button onClick={onReview}>{t("vpn.lost.changes")}</Button>}
          </div>
        )}
      </div>
    </section>
  );
}
