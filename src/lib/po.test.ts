import { describe, expect, it } from "vitest";
import { extractMessages, parsePo, poKey, serializePo } from "./po";

describe("catalogues .po", () => {
  it("extrait les chaînes marquées, avec contexte et pluriel", () => {
    const text = [
      'const a = _("Plus tard");',
      "<p>{_('Dans {n} min', { n })}</p>",
      'ngettext("{n} autre", "{n} autres", n)',
      'pgettext("vue", "M")',
      'foo_("ignoré"); x._("ignoré aussi")',
      '_("Plus tard")',
    ].join("\n");
    const out = extractMessages([{ path: "src/a.svelte", text }]);
    expect(out.map((e) => [e.context, e.msgid, e.plural, e.refs])).toEqual([
      [undefined, "Plus tard", undefined, ["src/a.svelte:1", "src/a.svelte:6"]],
      [undefined, "Dans {n} min", undefined, ["src/a.svelte:2"]],
      [undefined, "{n} autre", "{n} autres", ["src/a.svelte:3"]],
      ["vue", "M", undefined, ["src/a.svelte:4"]],
    ]);
  });

  it("refuse une chaîne qui n'est pas littérale", () => {
    expect(() => extractMessages([{ path: "a.ts", text: "_(label)" }])).toThrow(/littérale/);
  });

  it("relit ce qu'il écrit, guillemets et retours à la ligne compris", () => {
    const entries = [
      { msgid: 'Dire "bonjour"\nà tous', msgstr: ['Say "hello"\nto all'], refs: ["a.ts:1"] },
      { msgid: "{n} autre", plural: "{n} autres", msgstr: ["{n} other", "{n} others"], refs: [] },
      { context: "vue", msgid: "M", msgstr: ["M"], refs: [] },
    ];
    const parsed = parsePo(serializePo({ Language: "en" }, entries));
    expect(parsed.get('Dire "bonjour"\nà tous')?.msgstr).toEqual(['Say "hello"\nto all']);
    expect(parsed.get("{n} autre")).toMatchObject({ plural: "{n} autres", msgstr: ["{n} other", "{n} others"] });
    expect(parsed.get(poKey("M", "vue"))?.msgstr).toEqual(["M"]);
  });
});
