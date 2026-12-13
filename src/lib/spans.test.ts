import { describe, expect, it } from "vitest";
import { spanBars, spanDates } from "./spans";
import type { CalEvent } from "./types";

function allDay(id: string, date: string, next: string): CalEvent {
  return {
    id,
    calendar_id: "perso",
    title: id,
    description: null,
    location: null,
    start: { kind: "all_day", date },
    end: { kind: "all_day", date: next },
    status: "confirmed",
    kind: "default",
    conference: null,
    html_link: null,
  };
}

const week = ["2026-12-14", "2026-12-15", "2026-12-16", "2026-12-17", "2026-12-18", "2026-12-19", "2026-12-20"];

describe("spanBars", () => {
  it("fait une seule barre pour un événement sur plusieurs jours", () => {
    const [bar] = spanBars([allDay("séjour", "2026-12-17", "2026-12-20")], week);
    expect(bar).toMatchObject({ start: 3, span: 3, lane: 0, continuesBefore: false, continuesAfter: false });
  });

  it("range les barres qui se chevauchent sur des rangs différents", () => {
    const bars = spanBars(
      [
        allDay("a", "2026-12-14", "2026-12-17"),
        allDay("b", "2026-12-16", "2026-12-18"),
        allDay("c", "2026-12-17", "2026-12-18"),
      ],
      week,
    );
    expect(bars.map((b) => [b.event.id, b.lane])).toEqual([
      ["a", 0],
      ["b", 1],
      ["c", 0],
    ]);
  });

  it("coupe en fin de semaine et signale ce qui déborde de la vue", () => {
    const twoWeeks = [
      ...week,
      "2026-12-21",
      "2026-12-22",
      "2026-12-23",
      "2026-12-24",
      "2026-12-25",
      "2026-12-26",
      "2026-12-27",
    ];
    const bars = spanBars([allDay("vacances", "2026-12-10", "2026-12-23")], twoWeeks, 7);
    expect(bars).toMatchObject([
      { start: 0, span: 7, continuesBefore: true, continuesAfter: true },
      { start: 7, span: 2, continuesBefore: true, continuesAfter: false },
    ]);
  });

  it("décrit les jours couverts", () => {
    expect(spanDates(allDay("a", "2026-12-17", "2026-12-20"))).toBe("17–19 décembre");
    expect(spanDates(allDay("b", "2026-12-17", "2026-12-18"))).toBe("17 décembre");
  });
});
