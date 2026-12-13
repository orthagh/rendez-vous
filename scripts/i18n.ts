// Met à jour les catalogues src/locales/*.po à partir des chaînes marquées
// dans le code (`_()`, `ngettext()`, `pgettext()`) : les nouvelles chaînes
// arrivent vides, les traductions existantes sont gardées, les chaînes
// disparues du code sont retirées.
//
//   pnpm i18n          met à jour les catalogues
//   pnpm i18n --check  échoue si un catalogue est en retard ou incomplet

import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { extractMessages, parsePo, serializePo } from "../src/lib/po.ts";

const root = join(import.meta.dirname, "..");
const LANGS = { en: { plural: "nplurals=2; plural=(n != 1);" }, pt_BR: { plural: "nplurals=2; plural=(n > 1);" } };

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sources(path);
    return /\.(ts|svelte)$/.test(name) && !/\.test\.ts$/.test(name) && !["po.ts", "i18n.ts"].includes(name)
      ? [path]
      : [];
  });
}

const files = sources(join(root, "src")).map((path) => ({
  path: relative(root, path).replace(/\\/g, "/"),
  text: readFileSync(path, "utf8"),
}));
const messages = extractMessages(files);
const check = process.argv.includes("--check");
let problems = 0;

for (const [code, { plural }] of Object.entries(LANGS)) {
  const file = join(root, "src", "locales", `${code}.po`);
  let previous = "";
  try {
    previous = readFileSync(file, "utf8");
  } catch {}
  const old = parsePo(previous);
  const entries = messages.map((m) => {
    const key = m.context === undefined ? m.msgid : `${m.context}\u0004${m.msgid}`;
    return { ...m, msgstr: old.get(key)?.msgstr ?? [] };
  });
  const text = serializePo(
    {
      "Project-Id-Version": "Rendez-vous",
      Language: code,
      "MIME-Version": "1.0",
      "Content-Type": "text/plain; charset=UTF-8",
      "Content-Transfer-Encoding": "8bit",
      "Plural-Forms": plural,
    },
    entries,
  );
  const missing = entries.filter((e) => (e.plural === undefined ? !e.msgstr[0] : !e.msgstr[0] || !e.msgstr[1]));
  if (check) {
    if (text !== previous.replace(/\r\n/g, "\n")) {
      console.error(`${code}.po n'est pas à jour : lancer « pnpm i18n ».`);
      problems += 1;
    }
    for (const e of missing) {
      console.error(`${code}.po : à traduire « ${e.msgid} »`);
      problems += 1;
    }
  } else {
    writeFileSync(file, text);
    console.warn(`${code}.po : ${entries.length} chaînes, ${missing.length} à traduire`);
  }
}

process.exit(problems > 0 ? 1 : 0);
