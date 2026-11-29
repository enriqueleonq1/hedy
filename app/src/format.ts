// How numbers, money and times read in the UI.

import type { Language, Translate } from "./i18n";

/** "950", "182k", "2.4M". */
export function formatTokens(tokens: number): string {
  // 999 500 rounds to "1000k": from there on it reads as millions.
  if (tokens >= 999_500) return `${(tokens / 1_000_000).toFixed(1)}M`;
  if (tokens >= 1000) return `${Math.round(tokens / 1000)}k`;
  return `${tokens}`;
}

/** Latin American Spanish writes "83%", like English (Spain's "83 %" is not ours). */
const PERCENT_LOCALE: Record<Language, string> = { es: "es-419", en: "en" };
const percentFormats = new Map<Language, Intl.NumberFormat>();

/** "83%" from 83 (0–100), rounded to a whole number, in the language's own way. */
export function formatPercent(percent: number, language: Language): string {
  let format = percentFormats.get(language);
  if (!format) {
    format = new Intl.NumberFormat(PERCENT_LOCALE[language], { style: "percent", maximumFractionDigits: 0 });
    percentFormats.set(language, format);
  }
  return format.format(Math.round(percent) / 100);
}

/** "$3,10" in Spanish, "$3.10" in English; "—" when the cost is unknown. */
export function formatUsd(cost: number | null, language: Language): string {
  if (cost === null) return "—";
  const amount = cost.toFixed(2);
  return `$${language === "es" ? amount.replace(".", ",") : amount}`;
}

/** "42 s", "3 min 5 s". */
export function formatDuration(ms: number | null): string {
  if (ms === null) return "";
  const s = Math.round(ms / 1000);
  return s < 60 ? `${s} s` : `${Math.floor(s / 60)} min ${s % 60} s`;
}

/** "820 B", "4,8 KB" in Spanish, "4.8 KB" in English, "1,2 MB". */
export function formatBytes(bytes: number, language: Language): string {
  const decimal = (n: number) => (language === "es" ? n.toFixed(1).replace(".", ",") : n.toFixed(1));
  if (bytes < 1000) return `${bytes} B`;
  if (bytes < 1_000_000) return `${decimal(bytes / 1000)} KB`;
  return `${decimal(bytes / 1_000_000)} MB`;
}

/** How long something has been going on: "42 s", "6 min", "2 h 5 min", "3 d". */
export function formatElapsed(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  if (s < 60) return `${s} s`;
  if (s < 3600) return `${Math.floor(s / 60)} min`;
  if (s < 86_400) {
    const minutes = Math.floor((s % 3600) / 60);
    return minutes === 0 ? `${Math.floor(s / 3600)} h` : `${Math.floor(s / 3600)} h ${minutes} min`;
  }
  return `${Math.floor(s / 86_400)} d`;
}

/** "hace 3 días" / "3 days ago" from Unix seconds. */
export function timeAgo(seconds: number, t: Translate, now = Date.now() / 1000): string {
  const minutes = Math.max(0, Math.round((now - seconds) / 60));
  if (minutes < 1) return t("time.now");
  if (minutes < 60) return t("time.minutes", { n: minutes });
  const hours = Math.round(minutes / 60);
  if (hours < 24) return t("time.hours", { n: hours });
  const days = Math.round(hours / 24);
  if (days < 14) return days === 1 ? t("time.yesterday") : t("time.days", { n: days });
  if (days < 60) return t("time.weeks", { n: Math.round(days / 7) });
  const months = Math.round(days / 30);
  return months < 24 ? t("time.months", { n: months }) : t("time.years", { n: Math.round(months / 12) });
}
