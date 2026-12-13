// Catalogues de traduction au format gettext (.po) : lecture, écriture et
// extraction des chaînes marquées dans le code. Sans dépendance, pour servir
// à l'appli comme au script `pnpm i18n` (Node, types retirés à l'exécution).

export interface PoEntry {
  /** Contexte (`msgctxt`), pour distinguer deux chaînes identiques. */
  context?: string;
  msgid: string;
  /** Forme plurielle (`msgid_plural`). */
  plural?: string;
  /** Traductions : une, ou une par forme plurielle. */
  msgstr: string[];
  /** Emplacements dans le code (`#: fichier:ligne`). */
  refs: string[];
}

/** Clé d'une entrée : contexte et texte, séparés comme dans gettext. */
export function poKey(msgid: string, context?: string): string {
  return context === undefined ? msgid : `${context}\u0004${msgid}`;
}

function unquote(line: string): string {
  const body = line.trim().replace(/^"|"$/g, "");
  return body.replace(/\\(.)/g, (_m, c: string) => ({ n: "\n", t: "\t" })[c] ?? c);
}

function quote(text: string): string {
  return `"${text.replace(/\\/g, "\\\\").replace(/"/g, '\\"').replace(/\n/g, "\\n").replace(/\t/g, "\\t")}"`;
}

/** Lit un fichier .po ; l'en-tête (msgid vide) est ignoré. */
export function parsePo(text: string): Map<string, PoEntry> {
  const out = new Map<string, PoEntry>();
  let entry: PoEntry = { msgid: "", msgstr: [], refs: [] };
  let field: { set: (value: string) => void } | null = null;
  let started = false;
  const flush = () => {
    if (started && entry.msgid !== "") out.set(poKey(entry.msgid, entry.context), entry);
    entry = { msgid: "", msgstr: [], refs: [] };
    field = null;
    started = false;
  };
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (line === "") {
      flush();
      continue;
    }
    if (line.startsWith("#~")) continue;
    if (line.startsWith("#:")) {
      if (started && entry.msgstr.length > 0) flush();
      entry.refs.push(...line.slice(2).trim().split(/\s+/));
      continue;
    }
    if (line.startsWith("#")) continue;
    const m = line.match(/^(msgctxt|msgid_plural|msgid|msgstr(?:\[(\d+)\])?)\s+(".*")$/);
    if (m) {
      const [, keyword, index, value] = m;
      if ((keyword === "msgctxt" || keyword === "msgid") && entry.msgstr.length > 0) flush();
      started = true;
      const e = entry;
      if (keyword === "msgctxt") field = { set: (v) => (e.context = (e.context ?? "") + v) };
      else if (keyword === "msgid") field = { set: (v) => (e.msgid += v) };
      else if (keyword === "msgid_plural") field = { set: (v) => (e.plural = (e.plural ?? "") + v) };
      else {
        const i = Number(index ?? 0);
        e.msgstr[i] = "";
        field = { set: (v) => (e.msgstr[i] = (e.msgstr[i] ?? "") + v) };
      }
      if (keyword === "msgctxt") e.context = "";
      if (keyword === "msgid_plural") e.plural = "";
      field.set(unquote(value ?? '""'));
      continue;
    }
    if (line.startsWith('"') && field) field.set(unquote(line));
  }
  flush();
  return out;
}

/** Écrit un fichier .po : en-tête, puis une entrée par chaîne. */
export function serializePo(header: Record<string, string>, entries: PoEntry[]): string {
  const head = Object.entries(header)
    .map(([k, v]) => `"${k}: ${v}\\n"`)
    .join("\n");
  const blocks = entries.map((e) => {
    const lines: string[] = [];
    if (e.refs.length > 0) lines.push(`#: ${e.refs.join(" ")}`);
    if (e.context !== undefined) lines.push(`msgctxt ${quote(e.context)}`);
    lines.push(`msgid ${quote(e.msgid)}`);
    if (e.plural !== undefined) {
      lines.push(`msgid_plural ${quote(e.plural)}`);
      lines.push(`msgstr[0] ${quote(e.msgstr[0] ?? "")}`);
      lines.push(`msgstr[1] ${quote(e.msgstr[1] ?? "")}`);
    } else {
      lines.push(`msgstr ${quote(e.msgstr[0] ?? "")}`);
    }
    return lines.join("\n");
  });
  return `msgid ""\nmsgstr ""\n${head}\n\n${blocks.join("\n\n")}\n`;
}

/** Lit un littéral de chaîne JS à partir de `at` ; renvoie sa valeur et la fin. */
function readString(text: string, at: number): { value: string; end: number } | null {
  const q = text[at];
  if (q !== '"' && q !== "'") return null;
  let value = "";
  let i = at + 1;
  while (i < text.length && text[i] !== q) {
    if (text[i] === "\\") {
      const c = text[i + 1] ?? "";
      value += ({ n: "\n", t: "\t" } as Record<string, string>)[c] ?? c;
      i += 2;
    } else {
      value += text[i];
      i += 1;
    }
  }
  return i < text.length ? { value, end: i + 1 } : null;
}

/**
 * Chaînes marquées dans le code : `_("…")`, `ngettext("un", "plusieurs", n)`
 * et `pgettext("contexte", "…")`, littéraux seulement (variables en `{nom}`).
 */
export function extractMessages(files: { path: string; text: string }[]): PoEntry[] {
  const byKey = new Map<string, PoEntry>();
  const call = /(?<![\w$.])(_|ngettext|pgettext)\(\s*/g;
  for (const { path, text } of files) {
    for (const m of text.matchAll(call)) {
      const args: string[] = [];
      let at = (m.index ?? 0) + m[0].length;
      const wanted = m[1] === "_" ? 1 : 2;
      while (args.length < wanted) {
        const s = readString(text, at);
        if (!s) break;
        args.push(s.value);
        at = s.end;
        const comma = text.slice(at).match(/^\s*,\s*/);
        if (!comma) break;
        at += comma[0].length;
      }
      if (args.length < wanted) {
        throw new Error(
          `${path} : appel de ${m[1]} sans chaîne littérale (« ${text.slice(m.index, (m.index ?? 0) + 60)} »)`,
        );
      }
      const line = text.slice(0, m.index).split("\n").length;
      const ref = `${path}:${line}`;
      const [a = "", b = ""] = args;
      const entry: PoEntry =
        m[1] === "ngettext"
          ? { msgid: a, plural: b, msgstr: [], refs: [] }
          : m[1] === "pgettext"
            ? { context: a, msgid: b, msgstr: [], refs: [] }
            : { msgid: a, msgstr: [], refs: [] };
      const key = poKey(entry.msgid, entry.context);
      const existing = byKey.get(key);
      if (existing) existing.refs.push(ref);
      else byKey.set(key, { ...entry, refs: [ref] });
    }
  }
  return [...byKey.values()];
}
