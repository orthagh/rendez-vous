import { describe, expect, it } from "vitest";
import { isSafeExternal } from "./backend";
import { descriptionHtml } from "./sanitize";

describe("descriptionHtml", () => {
  it("laisse le texte brut tel quel", () => {
    expect(descriptionHtml("Apporter les clés\nmerci")).toBeNull();
  });

  it("garde liens et listes, retire scripts, images et styles", () => {
    const html = descriptionHtml(
      '<b>Ordre</b><ul><li>un</li></ul><a href="https://ex.com" onclick="x()" style="color:red">doc</a>' +
        '<img src="https://ex.com/p.png" onerror="alert(1)"><script>alert(1)</script><a href="javascript:alert(1)">piège</a>',
    );
    expect(html).toContain("<b>Ordre</b>");
    expect(html).toContain('<a href="https://ex.com">doc</a>');
    expect(html).not.toMatch(/img|script|onclick|onerror|style|javascript/);
  });
});

describe("isSafeExternal", () => {
  it("n'accepte que http et https", () => {
    expect(isSafeExternal("https://meet.google.com/abc")).toBe(true);
    expect(isSafeExternal("file:///C:/Windows/system32/calc.exe")).toBe(false);
    expect(isSafeExternal("javascript:alert(1)")).toBe(false);
    expect(isSafeExternal("pas une url")).toBe(false);
  });
});
