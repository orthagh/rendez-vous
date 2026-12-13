import { describe, expect, it } from "vitest";
import { formError, formFromEvent, formToInput, moveStart, newForm, nextHalfHour } from "./editor";
import type { CalEvent } from "./types";

const base: CalEvent = {
  id: "1",
  calendar_id: "perso",
  title: "Week-end",
  description: null,
  location: null,
  start: { kind: "all_day", date: "2026-12-19" },
  end: { kind: "all_day", date: "2026-12-21" },
  status: "confirmed",
  conference: null,
  html_link: null,
};

describe("formulaire d'événement", () => {
  it("journée entière : dernier jour inclus à l'écran, fin exclusive envoyée", () => {
    const form = formFromEvent(base);
    expect(form).toMatchObject({ allDay: true, startDate: "2026-12-19", endDate: "2026-12-20" });
    expect(formToInput(form).end).toEqual({ kind: "all_day", date: "2026-12-21" });
  });

  it("événement horaire : aller-retour sans perte", () => {
    const start = new Date(2026, 11, 14, 10, 0);
    const form = { ...newForm(start, "pro", 30), title: "  Point  ", location: " " };
    const input = formToInput(form);
    expect(input.title).toBe("Point");
    expect(input.location).toBeNull();
    expect(input.start).toMatchObject({ kind: "at", instant: start.toISOString() });
    const back = formFromEvent({ ...base, start: input.start, end: input.end });
    expect(back).toMatchObject({ startTime: "10:00", endTime: "10:30", allDay: false });
  });

  it("déplacer le début garde la durée", () => {
    const form = newForm(new Date(2026, 11, 14, 23, 30), "pro", 60);
    const moved = moveStart(form, "2026-12-15", "09:00");
    expect(moved).toMatchObject({ endDate: "2026-12-15", endTime: "10:00" });
  });

  it("refuse une fin avant le début", () => {
    const form = newForm(new Date(2026, 11, 14, 10, 0), "pro");
    expect(formError(form)).toBeNull();
    expect(formError({ ...form, endTime: "09:00", endDate: form.startDate })).toMatch(/fin/);
    expect(formError({ ...form, calendar_id: "" })).toMatch(/agenda/);
  });

  it("propose la prochaine demi-heure", () => {
    expect(nextHalfHour(new Date(2026, 11, 14, 10, 12)).getMinutes()).toBe(30);
    expect(nextHalfHour(new Date(2026, 11, 14, 10, 40)).getHours()).toBe(11);
  });
});
