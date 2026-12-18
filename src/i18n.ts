import en from "./locales/en.json";
import ko from "./locales/ko.json";
import type { AppLanguage } from "./types";

export type LocaleMessages = typeof en;

const LOCALES: Record<AppLanguage, LocaleMessages> = {
  en,
  ko,
};

export const DEFAULT_LANGUAGE: AppLanguage = "en";

export function normalizeLanguage(lang: string | null | undefined): AppLanguage {
  return lang === "ko" ? "ko" : "en";
}

export function getMessages(lang: AppLanguage): LocaleMessages {
  return LOCALES[lang] ?? LOCALES.en;
}

export function interpolate(
  template: string,
  params: Record<string, string | number>
): string {
  return template.replace(/\{(\w+)\}/g, (match, key: string) => {
    const value = params[key];
    return value === undefined ? match : String(value);
  });
}

function lookupPath(messages: LocaleMessages, path: string): string | null {
  let cursor: unknown = messages;
  for (const segment of path.split(".")) {
    if (cursor && typeof cursor === "object" && segment in cursor) {
      cursor = (cursor as Record<string, unknown>)[segment];
    } else {
      return null;
    }
  }
  return typeof cursor === "string" ? cursor : null;
}

export function applyDocumentTranslations(lang: AppLanguage, root: Document = document): void {
  const messages = getMessages(lang);
  root.documentElement.lang = lang;

  for (const el of root.querySelectorAll<HTMLElement>("[data-i18n]")) {
    const key = el.dataset.i18n;
    if (!key) continue;
    const text = lookupPath(messages, key);
    if (text !== null) {
      el.textContent = text;
    }
  }

  for (const el of root.querySelectorAll<HTMLElement>("[data-i18n-title]")) {
    const key = el.dataset.i18nTitle;
    if (!key) continue;
    const text = lookupPath(messages, key);
    if (text !== null) {
      el.setAttribute("title", text);
    }
  }

  for (const el of root.querySelectorAll<HTMLElement>("[data-i18n-aria-label]")) {
    const key = el.dataset.i18nAriaLabel;
    if (!key) continue;
    const text = lookupPath(messages, key);
    if (text !== null) {
      el.setAttribute("aria-label", text);
    }
  }
}

export function formatStatusLine(
  lang: AppLanguage,
  itemCount: number,
  windowCount: number
): string {
  const messages = getMessages(lang);
  const items = interpolate(
    itemCount === 1 ? messages.status.itemOne : messages.status.itemOther,
    { count: itemCount }
  );
  const windows = interpolate(
    windowCount === 1 ? messages.status.windowOne : messages.status.windowOther,
    { count: windowCount }
  );
  return interpolate(messages.status.summary, { items, windows });
}
