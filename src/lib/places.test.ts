import { describe, expect, it } from "vitest";
import { placeIcon, placeRuns } from "./places";
import type { CalEvent } from "./types";

function place(id: string, title: string, date: string, next: string): CalEvent {
  return {
    id,
    calendar_id: "pro",
    title,
    description: null,
    location: null,
    start: { kind: "all_day", date },
    end: { kind: "all_day", date: next },
    status: "confirmed",
    kind: "working_location",
    conference: null,
    html_link: null,
  };
}

describe("placeRuns", () => {
  const days = ["2026-12-14", "2026-12-15", "2026-12-16", "2026-12-17"];

  it("fusionne les jours voisins au même lieu", () => {
    const runs = placeRuns(
      [
        place("a", "Bureau", "2026-12-14", "2026-12-15"),
        place("b", "bureau", "2026-12-15", "2026-12-16"),
        place("c", "Domicile", "2026-12-16", "2026-12-17"),
      ],
      days,
    );
    expect(runs.map((r) => [r.title, r.start, r.span])).toEqual([
      ["Bureau", 0, 2],
      ["Domicile", 2, 1],
    ]);
  });

  it("coupe les bandes en fin de ligne et aux trous", () => {
    const events = days.map((d, i) => place(String(i), "Bureau", d, days[i + 1] ?? "2026-12-18"));
    expect(placeRuns(events, days, 2).map((r) => [r.start, r.span])).toEqual([
      [0, 2],
      [2, 2],
    ]);
    expect(placeRuns([events[0] as CalEvent, events[2] as CalEvent], days).map((r) => r.start)).toEqual([0, 2]);
  });

  it("choisit l'icône d'après le libellé", () => {
    expect(placeIcon("Domicile")).toBe("home");
    expect(placeIcon("Télétravail")).toBe("home");
    expect(placeIcon("Bureau de Paris")).toBe("building");
  });
});
