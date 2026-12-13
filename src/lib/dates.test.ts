import { describe, expect, it } from "vitest";
import { eventDays, eventsByDay, monthGrid } from "./dates";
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
