// Traductions façon gettext : le texte français du code sert de clé
// (`_("Plus tard")`) et les catalogues src/locales/*.po le traduisent.
// Une chaîne absente du catalogue reste en français. Les variables
// s'écrivent `{nom}` : `_("Dans {n} min", { n })`.
// `pnpm i18n` met les catalogues à jour depuis le code.

import enPo from "../locales/en.po?raw";
import ptBrPo from "../locales/pt_BR.po?raw";
import { type PoEntry, parsePo, poKey } from "./po";

export type Lang = "fr" | "en" | "pt_BR";
export type LangPref = "system" | Lang;

/** Langues proposées, chacune dans sa propre langue. */
export const LANGS: { value: Lang; label: string }[] = [
  { value: "fr", label: "Français" },
  { value: "en", label: "English" },
  { value: "pt_BR", label: "Português (Brasil)" },
];

const LANG_KEY = "rendez-vous.lang";

export function savedLangPref(): LangPref {
  const v = localStorage.getItem(LANG_KEY);
  return v === "fr" || v === "en" || v === "pt_BR" ? v : "system";
}

/** Enregistre la langue ; elle s'applique au rechargement de l'interface. */
export function saveLangPref(pref: LangPref): void {
  if (pref === "system") localStorage.removeItem(LANG_KEY);
  else localStorage.setItem(LANG_KEY, pref);
}

/** Langue du système : français, portugais, sinon anglais. */
export function systemLang(languages: readonly string[] = navigator.languages): Lang {
  for (const l of languages) {
    const code = l.toLowerCase();
    if (code.startsWith("fr")) return "fr";
    if (code.startsWith("pt")) return "pt_BR";
    if (code.startsWith("en")) return "en";
  }
  return "en";
}

function resolve(pref: LangPref): Lang {
  return pref === "system" ? systemLang() : pref;
}

/** Langue de l'interface, fixée au démarrage. */
export const lang: Lang = resolve(savedLangPref());

/** Locale BCP 47 pour les dates et les nombres (Intl). Heures sur 24 h
 * partout, comme la grille horaire (« -u-hc-h23 » : pas d'AM/PM en anglais). */
export const locale = ({ fr: "fr-FR", en: "en-US-u-hc-h23", pt_BR: "pt-BR" } as const)[lang];

const SOURCES: Record<Lang, string | null> = { fr: null, en: enPo, pt_BR: ptBrPo };

let catalog: Map<string, PoEntry> | null = null;
function entries(): Map<string, PoEntry> {
  if (!catalog) {
    const source = SOURCES[lang];
    catalog = source ? parsePo(source) : new Map();
  }
  return catalog;
}

const plurals = new Intl.PluralRules(locale);

function fill(text: string, vars?: Record<string, string | number>): string {
  if (!vars) return text;
  return text.replace(/\{(\w+)\}/g, (all, name: string) => {
    const v = vars[name];
    return v === undefined ? all : String(v);
  });
}

/** Traduit une chaîne. */
export function _(msgid: string, vars?: Record<string, string | number>): string {
  return fill(entries().get(msgid)?.msgstr[0] || msgid, vars);
}

/** Traduit une chaîne selon son contexte (deux sens pour un même texte). */
export function pgettext(context: string, msgid: string, vars?: Record<string, string | number>): string {
  return fill(entries().get(poKey(msgid, context))?.msgstr[0] || msgid, vars);
}

/** Singulier ou pluriel selon `n` ; `{n}` est disponible dans le texte. */
export function ngettext(singular: string, plural: string, n: number, vars?: Record<string, string | number>): string {
  const one = plurals.select(n) === "one";
  const tr = entries().get(singular)?.msgstr[one ? 0 : 1];
  return fill(tr || (one ? singular : plural), { n, ...vars });
}
