import { useId, useState } from "react";

import { useAction } from "../../api/context";
import type { Account, Overview, SettingKey } from "../../api/types";
import { Field } from "../../components/ui/controls";
import { useT } from "../../i18n";

/** The API providers whose address and price can be set (`api_url.*`, `api_price.*`). */
const APIS = {
  kimi: { name: "Kimi", placeholder: "https://api.moonshot.ai/v1" },
  gemini: { name: "Gemini", placeholder: "https://generativelanguage.googleapis.com/v1beta/openai" },
} as const;

type ApiProvider = keyof typeof APIS;

const isApiProvider = (provider: string): provider is ApiProvider => provider in APIS;

/**
 * "Avanzado" of an API-key account: its provider's address and price, which
 * few people touch, closed by default. This is their only home (Ajustes →
 * Avanzado points here); they apply to every key of that provider.
 */
export function ApiAdvanced({ account, overview }: { account: Account; overview: Overview }) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const detailId = useId();
  const setSetting = useAction((api, vars: { key: SettingKey; value: string | null }) =>
    api.setSetting(vars.key, vars.value),
  );
  const provider = account.provider;
  if (account.kind !== "apiKey" || !isApiProvider(provider)) return null;
  const { name, placeholder } = APIS[provider];
  const url = overview.apiUrls[provider] ?? "";
  const price = overview.apiPrices[provider] ?? "";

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
        <p className="usage__note">{t("accounts.card.advancedHint", { provider: name })}</p>
        <Field label={t("settings.apiUrl", { name })} hint={t("settings.apiUrlHint")}>
          {(id) => (
            <input
              id={id}
              className="mono"
              key={url}
              defaultValue={url}
              placeholder={placeholder}
              spellCheck={false}
              onBlur={(e) =>
                e.target.value.trim() !== url && setSetting.mutate({ key: `api_url.${provider}`, value: e.target.value })
              }
            />
          )}
        </Field>
        <PriceFields
          key={price}
          name={name}
          price={price}
          onSave={(value) => setSetting.mutate({ key: `api_price.${provider}`, value })}
        />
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
