import { useId, useState } from "react";

import { useAction } from "../../api/context";
import type { Account, Overview, SettingKey } from "../../api/types";
import { endpointOf, isApiProvider, officialApiUrl, PUBLISHED_PRICES } from "../../components/apiEndpoints";
import { Button } from "../../components/ui/Button";
import { Field } from "../../components/ui/controls";
import { useT } from "../../i18n";
import { EndpointPicker } from "./EndpointPicker";

/**
 * "Avanzado" of an API-key account, closed by default: how this account
 * pays (its own address: the GLM Coding Plan, Kimi Code, a proxy) and its
 * provider's price, which every key of that provider shares. Ajustes →
 * Avanzado points here.
 */
export function ApiAdvanced({ account, overview }: { account: Account; overview: Overview }) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const detailId = useId();
  const setSetting = useAction((api, vars: { key: SettingKey; value: string | null }) =>
    api.setSetting(vars.key, vars.value),
  );
  const setUrl = useAction((api, url: string | null) => api.setAccountApiUrl(account.id, url));
  const provider = account.provider;
  if (account.kind !== "apiKey" || !isApiProvider(provider)) return null;
  const name = account.providerName;
  const official = officialApiUrl(provider);
  const url = account.apiUrl ?? overview.apiUrls[provider] ?? official;
  const price = overview.apiPrices[provider] ?? "";
  // A per-token price fits pay as you go only, not a plan's quota (Coding Plan, Kimi Code).
  const published = endpointOf(provider, url)?.id === "paygo" ? PUBLISHED_PRICES[provider] : undefined;
  const savePrice = (value: string | null) => setSetting.mutate({ key: `api_price.${provider}`, value });

  return (
    <div className="account-advanced">
      <button
        type="button"
        className="disclosure disclosure--quiet"
        aria-expanded={open}
        aria-controls={detailId}
        onClick={() => setOpen((o) => !o)}
      >
        <span className="disclosure__mark" aria-hidden>
          ›
        </span>
        {t("accounts.card.advanced")}
      </button>
      <div id={detailId} className="account-advanced__body" hidden={!open}>
        {/* What is this account's, apart from what all keys of its provider share. */}
        <section className="account-advanced__group" aria-label={t("accounts.advanced.thisAccount")}>
          <span className="account-advanced__scope">{t("accounts.advanced.thisAccount")}</span>
          <EndpointPicker
            custom
            provider={provider}
            providerName={name}
            url={url}
            // The official address is no address of its own: the provider's applies.
            onChange={(next) => setUrl.mutate(next === official ? null : next)}
          />
        </section>
        <section
          className="account-advanced__group"
          aria-label={t("accounts.advanced.allAccounts", { provider: name })}
        >
          <span className="account-advanced__scope">{t("accounts.advanced.allAccounts", { provider: name })}</span>
          <Field label={t("settings.price", { name })} hint={t("settings.priceHint")}>
            {(id) => (
              <input
                id={id}
                className="mono"
                key={price}
                defaultValue={price}
                placeholder={t("settings.pricePlaceholder")}
                spellCheck={false}
                onBlur={(e) => e.target.value.trim() !== price && savePrice(e.target.value.trim() || null)}
              />
            )}
          </Field>
          {!price && published && (
            <div className="account-advanced__price">
              <Button small onClick={() => savePrice(published.price)}>
                {t("accounts.price.use", {
                  price: published.price.replace("/", " / "),
                })}
              </Button>
              <span className="usage__note">{t(published.note)}</span>
            </div>
          )}
        </section>
      </div>
    </div>
  );
}
