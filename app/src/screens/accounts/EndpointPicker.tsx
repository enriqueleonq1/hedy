import { useId, useState } from "react";

import type { ApiProviderId } from "../../api/types";
import { API_ENDPOINTS, endpointOf } from "../../components/apiEndpoints";
import { Segmented } from "../../components/ui/controls";
import { useT } from "../../i18n";

const OTHER = "other";

/**
 * How an API provider is paid (pay as you go, the GLM Coding Plan, Kimi
 * Code, China), which fixes the address its keys work on. `custom` adds
 * "Otra", for a proxy. Shows nothing for a provider with one way to pay
 * unless `custom` is on.
 */
export function EndpointPicker({
  provider,
  providerName,
  url,
  onChange,
  custom = false,
}: {
  provider: ApiProviderId;
  providerName: string;
  url: string;
  onChange: (url: string) => void;
  custom?: boolean;
}) {
  const t = useT();
  const endpoints = API_ENDPOINTS[provider];
  const known = endpointOf(provider, url);
  // "Otra" stays picked while its address is being typed.
  const [typing, setTyping] = useState(false);
  const picked = known && !typing ? known.id : custom ? OTHER : (endpoints[0]?.id ?? "");
  if (endpoints.length < 2 && !custom) return null;

  const options = endpoints.map((e) => ({ value: e.id, label: t(e.label) }));
  if (custom) options.push({ value: OTHER, label: t("accounts.endpoint.other") });
  const shown = endpoints.find((e) => e.id === picked);

  return (
    <div className="endpoint-picker">
      <span className="field__label">{t("accounts.endpoint.title", { provider: providerName })}</span>
      <Segmented
        label={t("accounts.endpoint.title", { provider: providerName })}
        value={picked}
        options={options}
        onChange={(id) => {
          setTyping(id === OTHER);
          const endpoint = endpoints.find((e) => e.id === id);
          if (endpoint) onChange(endpoint.url);
        }}
      />
      {picked === OTHER ? (
        <OtherAddress initial={known ? "" : url} onDone={onChange} />
      ) : (
        shown && (
          <p className="hint endpoint-picker__url">
            <span className="mono">{shown.url}</span> · {t(shown.hint)}
          </p>
        )
      )}
    </div>
  );
}

function OtherAddress({ initial, onDone }: { initial: string; onDone: (url: string) => void }) {
  const t = useT();
  const id = useId();
  return (
    <div className="field">
      <label className="sr-only" htmlFor={id}>
        {t("accounts.endpoint.address")}
      </label>
      <input
        id={id}
        className="mono"
        defaultValue={initial}
        placeholder="https://"
        spellCheck={false}
        onBlur={(e) => e.target.value.trim() && e.target.value.trim() !== initial && onDone(e.target.value.trim())}
      />
      <p className="hint">{t("accounts.endpoint.otherHint")}</p>
    </div>
  );
}
