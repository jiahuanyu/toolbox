import { zhCN, type TranslationKey } from "./zh-CN";

export function t(key: TranslationKey): string {
  return zhCN[key];
}

export function hasTranslation(key: string): key is TranslationKey {
  return key in zhCN;
}
