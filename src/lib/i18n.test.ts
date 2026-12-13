import { describe, expect, it } from "vitest";
import { systemLang } from "./i18n";

describe("langue", () => {
  it("suit la langue du système, anglais par défaut", () => {
    expect(systemLang(["fr-FR", "en"])).toBe("fr");
    expect(systemLang(["pt-BR"])).toBe("pt_BR");
    expect(systemLang(["pt-PT"])).toBe("pt_BR");
    expect(systemLang(["de-DE", "en-GB"])).toBe("en");
    expect(systemLang(["ja"])).toBe("en");
  });
});
