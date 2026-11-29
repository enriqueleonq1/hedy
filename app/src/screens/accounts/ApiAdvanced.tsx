import { useId, useState } from "react";

import { useAction } from "../../api/context";
import type { Account, Overview, SettingKey } from "../../api/types";
import { endpointOf, isApiProvider, officialApiUrl, PUBLISHED_PRICES } from "../../components/apiEndpoints";
import { Button } from "../../components/ui/Button";
import { Disclosure } from "../../components/ui/Disclosure";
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
      <Disclosure open={open} controls={detailId} onToggle={() => setOpen((o) => !o)}>
        {t("accounts.card.advanced")}
      </Disclosure>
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
        <section className="account-advanced__group" aria-label={t("accounts.advanced.allAccounts", { provider: name })}>
          <span className="account-advanced__scope">{t("accounts.advanced.allAccounts", { provider: name })}</span>
          <PriceFields key={price} name={name} price={price} onSave={savePrice} />
          {!price && published && (
            <div className="account-advanced__price">
              <Button small onClick={() => savePrice(published.price)}>
                {t("accounts.price.use", { price: published.price.replace("/", " / ") })}
              </Button>
              <span className="usage__note">{t(published.note)}</span>
            </div>
          )}
        </section>
      </div>
    </div>
  );
}

/** "0,60" or "0.60" as a price: a number, zero or more. */
function priceNumber(text: string): number | null {
  const value = Number(text.trim().replace(",", "."));
  return text.trim() !== "" && Number.isFinite(value) && value >= 0 ? value : null;
}

/**
 * The price as two numbers, input and output in USD per million tokens, kept
 * in the setting's "input/output" form. Saved on leaving a field once both are
 * numbers (or both empty, which clears it); otherwise it says what is missing.
 */
function PriceFields({ name, price, onSave }: { name: string; price: string; onSave: (value: string | null) => void }) {
  const t = useT();
  const id = useId();
  const [savedIn = "", savedOut = ""] = price.split("/").map((part) => part.trim());
  const [input, setInput] = useState(savedIn);
  const [output, setOutput] = useState(savedOut);
  const [problem, setProblem] = useState(false);
  const save = () => {
    if (input.trim() === "" && output.trim() === "") {
      setProblem(false);
      if (price) onSave(null);
      return;
    }
    const a = priceNumber(input);
    const b = priceNumber(output);
    setProblem(a === null || b === null);
    if (a === null || b === null) return;
    const value = `${a}/${b}`;
    if (value !== price) onSave(value);
  };
  const field = (label: string, value: string, set: (v: string) => void) => (
    <label className="price-fields__field">
      <span className="small muted">{label}</span>
      <span className="price-fields__input">
        <input
          className="mono"
          inputMode="decimal"
          value={value}
          placeholder="0.00"
          spellCheck={false}
          aria-label={label}
          aria-describedby={`${id}-hint`}
          aria-invalid={problem || undefined}
          onChange={(e) => set(e.target.value)}
          onBlur={save}
        />
        <span className="small muted">USD</span>
      </span>
    </label>
  );
  return (
    <fieldset className="field price-fields">
      <legend className="field__label">{t("settings.price", { name })}</legend>
      <div className="price-fields__row">
        {field(t("settings.priceInput"), input, setInput)}
        {field(t("settings.priceOutput"), output, setOutput)}
      </div>
      {problem ? (
        <p id={`${id}-hint`} className="small error-text" role="alert">
          {t("settings.priceBoth")}
        </p>
      ) : (
        <p id={`${id}-hint`} className="hint">
          {t("settings.priceHint")}
        </p>
      )}
    </fieldset>
  );
}
