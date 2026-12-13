import { describe, expect, it } from "vitest";
import { dayKey, eventDays, eventsByDay, layoutDay, monthGrid, shiftFocus, viewDays, viewTitle } from "./dates";
import type { CalEvent } from "./types";

function ev(id: string, start: CalEvent["start"], end: CalEvent["end"]): CalEvent {
  return {
    id,
    calendar_id: "cal",
    title: id,
    description: null,
    location: null,
    start,
    end,
    status: "confirmed",
    conference: null,
    html_link: null,
  };
}

const local = (y: number, m: number, d: number, h = 0, min = 0) => new Date(y, m - 1, d, h, min).toISOString();

describe("monthGrid", () => {
  it("commence le lundi précédant le 1er", () => {
    // 1er décembre 2026 = mardi
    const grid = monthGrid(2026, 12);
    expect(grid).toHaveLength(42);
    expect(grid[0]).toBe("2026-11-30");
    expect(grid[1]).toBe("2026-12-01");
    expect(grid[41]).toBe("2027-01-10");
  });

  it("accepte un début de semaine le dimanche", () => {
    expect(monthGrid(2026, 12, 0)[0]).toBe("2026-11-29");
  });
});

describe("eventDays", () => {
  it("traite la fin des journées entières comme exclusive", () => {
    const e = ev("vacances", { kind: "all_day", date: "2026-12-24" }, { kind: "all_day", date: "2026-12-27" });
    expect(eventDays(e)).toEqual(["2026-12-24", "2026-12-25", "2026-12-26"]);
  });

  it("étale un événement qui passe minuit", () => {
    const e = ev(
      "réveillon",
      { kind: "at", instant: local(2026, 12, 31, 20) },
      { kind: "at", instant: local(2027, 1, 1, 2) },
    );
    expect(eventDays(e)).toEqual(["2026-12-31", "2027-01-01"]);
  });

  it("ne déborde pas sur le lendemain quand la fin tombe à minuit", () => {
    const e = ev(
      "soirée",
      { kind: "at", instant: local(2026, 12, 14, 20) },
      { kind: "at", instant: local(2026, 12, 15) },
    );
    expect(eventDays(e)).toEqual(["2026-12-14"]);
  });
});

describe("eventsByDay", () => {
  it("place les journées entières en premier puis trie par heure", () => {
    const days = ["2026-12-14"];
    const map = eventsByDay(
      [
        ev("b", { kind: "at", instant: local(2026, 12, 14, 14) }, { kind: "at", instant: local(2026, 12, 14, 15) }),
        ev("a", { kind: "at", instant: local(2026, 12, 14, 9) }, { kind: "at", instant: local(2026, 12, 14, 10) }),
        ev("journée", { kind: "all_day", date: "2026-12-14" }, { kind: "all_day", date: "2026-12-15" }),
      ],
      days,
    );
    expect(map.get("2026-12-14")?.map((e) => e.title)).toEqual(["journée", "a", "b"]);
  });

  it("ignore les événements annulés", () => {
    const e = ev("x", { kind: "all_day", date: "2026-12-14" }, { kind: "all_day", date: "2026-12-15" });
    e.status = "cancelled";
    expect(eventsByDay([e], ["2026-12-14"]).get("2026-12-14")).toEqual([]);
  });
});

describe("vues", () => {
  it("la semaine commence le lundi", () => {
    // 13 décembre 2026 = dimanche
    const days = viewDays("week", new Date(2026, 11, 13));
    expect(days[0]).toBe("2026-12-07");
    expect(days[6]).toBe("2026-12-13");
  });

  it("le mois suivant garde un jour valide", () => {
    const next = shiftFocus("month", new Date(2027, 0, 31), 1);
    expect(dayKey(next)).toBe("2027-02-28");
    expect(dayKey(shiftFocus("week", new Date(2026, 11, 13), -1))).toBe("2026-12-06");
  });

  it("trimestre et année couvrent des mois entiers", () => {
    const quarter = viewDays("quarter", new Date(2026, 10, 20));
    expect(quarter[0]).toBe("2026-10-01");
    expect(quarter.at(-1)).toBe("2026-12-31");
    expect(viewDays("year", new Date(2028, 5, 1))).toHaveLength(366);
    expect(dayKey(shiftFocus("quarter", new Date(2026, 10, 30), 1))).toBe("2027-02-28");
    expect(dayKey(shiftFocus("year", new Date(2028, 1, 29), 1))).toBe("2029-02-28");
    expect(viewTitle("quarter", new Date(2026, 10, 20))).toBe("oct. – déc. 2026");
    expect(viewTitle("year", new Date(2026, 10, 20))).toBe("2026");
  });

  it("titre de semaine à cheval sur deux mois", () => {
    expect(viewTitle("week", new Date(2026, 11, 31))).toBe("28 déc. – 3 janv. 2027");
  });
});

describe("layoutDay", () => {
  const at = (h: number, m = 0) => ({ kind: "at" as const, instant: local(2026, 12, 14, h, m) });

  it("partage la largeur entre événements qui se chevauchent", () => {
    const placed = layoutDay(
      [ev("a", at(9), at(10)), ev("b", at(9, 30), at(11)), ev("c", at(10), at(10, 30)), ev("d", at(14), at(15))],
      "2026-12-14",
    );
    const byId = Object.fromEntries(placed.map((p) => [p.event.id, p]));
    expect(byId.a).toMatchObject({ top: 540, height: 60, column: 0, columns: 2 });
    expect(byId.b).toMatchObject({ column: 1, columns: 2 });
    expect(byId.c).toMatchObject({ column: 0, columns: 2 });
    expect(byId.d).toMatchObject({ column: 0, columns: 1 });
  });

  it("ignore journées entières et événements sur plusieurs jours", () => {
    const placed = layoutDay(
      [
        ev("jour", { kind: "all_day", date: "2026-12-14" }, { kind: "all_day", date: "2026-12-15" }),
        ev("nuit", at(22), { kind: "at", instant: local(2026, 12, 15, 2) }),
        ev("court", at(8), at(8, 5)),
      ],
      "2026-12-14",
    );
    expect(placed.map((p) => p.event.id)).toEqual(["court"]);
    expect(placed[0]?.height).toBe(20);
  });
});
