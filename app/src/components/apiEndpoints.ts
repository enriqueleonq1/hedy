// Where each API provider is called and where its keys and billing live
// (docs/decisions.md §62). The official address is the first endpoint;
// the backend (`Provider::api_base_url`) has the same defaults.

import type { ApiProviderId, ProviderId } from "../api/types";
import type { MessageKey } from "../i18n";

/** One way to pay a provider, with the address its keys work on. */
export interface ApiEndpoint {
  id: string;
  label: MessageKey;
  url: string;
  hint: MessageKey;
}

export const API_ENDPOINTS: Record<ApiProviderId, ApiEndpoint[]> = {
  kimi: [
    { id: "paygo", label: "accounts.endpoint.paygo", url: "https://api.moonshot.ai/v1", hint: "accounts.endpoint.kimiPaygo" },
    { id: "code", label: "accounts.endpoint.kimiCode", url: "https://api.kimi.ai/coding/v1", hint: "accounts.endpoint.kimiCodeHint" },
    { id: "china", label: "accounts.endpoint.china", url: "https://api.moonshot.cn/v1", hint: "accounts.endpoint.kimiChina" },
  ],
  glm: [
    { id: "paygo", label: "accounts.endpoint.paygo", url: "https://api.z.ai/api/paas/v4", hint: "accounts.endpoint.glmPaygo" },
    {
      id: "coding",
      label: "accounts.endpoint.codingPlan",
      url: "https://api.z.ai/api/coding/paas/v4",
      hint: "accounts.endpoint.glmCodingHint",
    },
    { id: "china", label: "accounts.endpoint.china", url: "https://open.bigmodel.cn/api/paas/v4", hint: "accounts.endpoint.glmChina" },
  ],
  deepseek: [{ id: "paygo", label: "accounts.endpoint.paygo", url: "https://api.deepseek.com", hint: "accounts.endpoint.deepseekPaygo" }],
  gemini: [
    {
      id: "paygo",
      label: "accounts.endpoint.paygo",
      url: "https://generativelanguage.googleapis.com/v1beta/openai",
      hint: "accounts.endpoint.geminiPaygo",
    },
  ],
};

export const isApiProvider = (provider: ProviderId): provider is ApiProviderId => provider in API_ENDPOINTS;

/** The official address of an API provider. */
export function officialApiUrl(provider: ApiProviderId): string {
  return API_ENDPOINTS[provider][0]?.url ?? "";
}

/** The endpoint `url` is, if it is one of the provider's own. */
export function endpointOf(provider: ProviderId, url: string | null | undefined): ApiEndpoint | undefined {
  if (!isApiProvider(provider) || !url) return undefined;
  const clean = url.trim().replace(/\/+$/, "");
  return API_ENDPOINTS[provider].find((e) => e.url === clean);
}

/** Where a key is created, from each provider's quick start (checked Nov 2026). */
export const KEY_PAGES: Record<ApiProviderId, string> = {
  kimi: "https://platform.kimi.ai/console/api-keys",
  gemini: "https://aistudio.google.com/apikey",
  deepseek: "https://platform.deepseek.com/api_keys",
  glm: "https://z.ai/manage-apikey/apikey-list",
};

/** Where to see the spend of a provider whose balance has no API. */
export const BILLING_PAGES: Partial<Record<ApiProviderId, string>> = {
  glm: "https://z.ai/manage-apikey/billing",
};

/**
 * The published price of each provider's default model, USD per million
 * tokens (input/output), with the month it was read. A suggestion only: the
 * user copies it into `api_price.*` by choice.
 */
export const PUBLISHED_PRICES: Partial<Record<ApiProviderId, { price: string; model: string; note: MessageKey }>> = {
  deepseek: { price: "1.32/3.96", model: "deepseek-v4-pro", note: "accounts.price.deepseekNote" },
  glm: { price: "1.4/4.4", model: "glm-5.3", note: "accounts.price.glmNote" },
};
