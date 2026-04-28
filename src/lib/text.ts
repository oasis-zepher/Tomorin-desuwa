export type { LocalLineCategory } from "./localLines";

export function trimUserText(value: string) {
  return value.trim().replace(/\s+/g, " ");
}

export function isMeaningfulText(value: string) {
  return trimUserText(value).length > 0;
}
