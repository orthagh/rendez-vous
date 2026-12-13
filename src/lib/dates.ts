// Calculs de dates pour les vues. Les jours sont des clés « AAAA-MM-JJ »
// dans le fuseau local de la machine.

import type { CalEvent, EventTime } from "./types";

export type DayKey = string;

const pad = (n: number) => String(n).padStart(2, "0");

export function dayKey(d: Date): DayKey {
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/** Minuit local du jour `key`. */
export function parseDayKey(key: DayKey): Date {
  const [y = 1970, m = 1, d = 1] = key.split("-").map(Number);
  return new Date(y, m - 1, d);
}

export function addDays(d: Date, days: number): Date {
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() + days);
}

/**
 * Les 42 jours (6 semaines) affichés pour un mois, en commençant au
 * `weekStartsOn` (0 = dimanche, 1 = lundi) qui précède ou égale le 1er.
 */
export function monthGrid(year: number, month: number, weekStartsOn = 1): DayKey[] {
  const first = new Date(year, month - 1, 1);
  const offset = (first.getDay() - weekStartsOn + 7) % 7;
  const start = addDays(first, -offset);
  return Array.from({ length: 42 }, (_, i) => dayKey(addDays(start, i)));
}

function startInstant(t: EventTime): Date {
  return t.kind === "all_day" ? parseDayKey(t.date) : new Date(t.instant);
}

export function isAllDay(e: CalEvent): boolean {
  return e.start.kind === "all_day";
}

/** Jours locaux couverts par un événement (fin exclusive). */
export function eventDays(e: CalEvent): DayKey[] {
  const start = startInstant(e.start);
  const end = startInstant(e.end);
  const lastMoment = new Date(Math.max(start.getTime(), end.getTime() - 1));
  const days: DayKey[] = [];
  for (let d = parseDayKey(dayKey(start)); d <= lastMoment; d = addDays(d, 1)) {
    days.push(dayKey(d));
  }
  return days.length > 0 ? days : [dayKey(start)];
}

/** Événements par jour, journées entières d'abord puis par heure. */
export function eventsByDay(events: CalEvent[], days: DayKey[]): Map<DayKey, CalEvent[]> {
  const wanted = new Set(days);
  const map = new Map<DayKey, CalEvent[]>(days.map((d) => [d, []]));
  for (const e of events) {
    if (e.status === "cancelled") continue;
    for (const d of eventDays(e)) {
      if (wanted.has(d)) map.get(d)?.push(e);
    }
  }
  for (const list of map.values()) {
    list.sort(
      (a, b) =>
        Number(isAllDay(b)) - Number(isAllDay(a)) ||
        startInstant(a.start).getTime() - startInstant(b.start).getTime() ||
        a.title.localeCompare(b.title),
    );
  }
  return map;
}

const timeFmt = new Intl.DateTimeFormat("fr-FR", { hour: "2-digit", minute: "2-digit" });

export function formatStart(e: CalEvent): string {
  return e.start.kind === "all_day" ? "" : timeFmt.format(new Date(e.start.instant));
}
