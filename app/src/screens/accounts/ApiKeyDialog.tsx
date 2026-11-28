import { useState } from "react";
import { useQueryClient } from "@tanstack/react-query";

import { errorMessage, useApi } from "../../api/context";
import type { Account, KeyCheck } from "../../api/types";
import { isApiProvider, KEY_PAGES } from "../../components/apiEndpoints";
import { formatBalance } from "../../components/planUsage";
import { Button } from "../../components/ui/Button";
import { Dialog } from "../../components/ui/Dialog";
import { Field } from "../../components/ui/controls";
import { useToast } from "../../components/ui/Toast";
import { useLanguage, useT } from "../../i18n";

/**
 * The key goes straight to the OS keyring; it is never shown again. Saving
 * also tries it with a call that costs nothing: a rejected key keeps the
 * dialog open, so it is fixed here rather than in the first task.
 */
export function ApiKeyDialog({ account, onClose }: { account: Account; onClose: () => void }) {
  const t = useT();
  const language = useLanguage();
  const api = useApi();
  const client = useQueryClient();
  const toast = useToast();
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState(false);
  const [rejected, setRejected] = useState<string | null>(null);
  const page = isApiProvider(account.provider) ? KEY_PAGES[account.provider] : null;
  const provider = account.providerName;

  async function save() {
    if (!key.trim() || busy) return;
    setBusy(true);
    setRejected(null);
    try {
      await api.setApiKey(account.id, key);
      const check: KeyCheck = await api
        .checkApiKey(account.id)
        .catch((e: unknown) => ({ state: "unknown", detail: errorMessage(e, t) }) as const);
      // The key's state and, where the check read one, the balance.
      void client.invalidateQueries();
      if (check.state === "rejected") {
        setRejected(t("accounts.key.rejected", { provider, status: check.status }));
        return;
      }
      if (check.state === "works") {
        toast.info(
          check.balance
            ? t("accounts.key.worksBalance", { provider, balance: formatBalance(check.balance, language) })
            : t("accounts.key.works", { provider }),
        );
      } else {
        toast.info(t("accounts.key.unknown", { detail: check.detail }));
      }
      onClose();
    } catch (e) {
      toast.error(errorMessage(e, t));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      title={t("accounts.key.title", { name: account.name })}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t("common.cancel")}</Button>
          <Button variant="primary" disabled={!key.trim() || busy} onClick={() => void save()}>
            {busy ? t("accounts.key.checking") : t("accounts.key.save")}
          </Button>
        </>
      }
    >
      <Field label={t("accounts.key.label")} hint={t("accounts.key.hint")}>
        {(id) => (
          <input
            id={id}
            type="password"
            autoComplete="off"
            value={key}
            aria-invalid={rejected ? true : undefined}
            onChange={(e) => {
              setKey(e.target.value);
              setRejected(null);
            }}
            onKeyDown={(e) => e.key === "Enter" && void save()}
          />
        )}
      </Field>
      {page && (
        <p className="hint">
          {t("accounts.key.where")}{" "}
          <button type="button" className="link-btn" onClick={() => void api.openLink(page)}>
            {page.replace(/^https:\/\//, "")}
          </button>
        </p>
      )}
      {rejected && (
        <p className="error-text" role="alert">
          {rejected}
        </p>
      )}
    </Dialog>
  );
}
