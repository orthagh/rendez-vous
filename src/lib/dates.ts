// Calculs de dates pour les vues. Les jours sont des clés « AAAA-MM-JJ »
// dans le fuseau local de la machine.

import { _, locale, pgettext } from "./i18n";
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

const timeFmt = new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit" });

export function formatStart(e: CalEvent): string {
  return e.start.kind === "all_day" ? "" : timeFmt.format(new Date(e.start.instant));
}

/** Clé unique d'un événement : un même identifiant peut exister dans deux agendas. */
export function eventKey(e: CalEvent): string {
  return `${e.calendar_id}/${e.id}`;
}

export type ViewKind = "day" | "week" | "month" | "quarter" | "year";

export const VIEW_KINDS: readonly ViewKind[] = ["day", "week", "month", "quarter", "year"];

/** Mois (1–12) affichés par les vues Trimestre et Année. */
export function viewMonths(view: "quarter" | "year", focus: Date): { year: number; month: number }[] {
  const year = focus.getFullYear();
  const first = view === "year" ? 1 : Math.floor(focus.getMonth() / 3) * 3 + 1;
  const count = view === "year" ? 12 : 3;
  return Array.from({ length: count }, (_, i) => ({ year, month: first + i }));
}

/** Tous les jours d'une suite de mois, du 1er du premier au dernier du dernier. */
function monthsSpan(months: { year: number; month: number }[]): DayKey[] {
  const first = months[0];
  const last = months[months.length - 1];
  if (!first || !last) return [];
  const out: DayKey[] = [];
  const end = new Date(last.year, last.month, 1);
  for (let d = new Date(first.year, first.month - 1, 1); d < end; d = addDays(d, 1)) out.push(dayKey(d));
  return out;
}

export function startOfWeek(d: Date, weekStartsOn = 1): Date {
  return addDays(d, -((d.getDay() - weekStartsOn + 7) % 7));
}

/** Jours affichés par une vue autour du jour `focus`. */
export function viewDays(view: ViewKind, focus: Date): DayKey[] {
  const span = (start: Date, n: number) => Array.from({ length: n }, (_, i) => dayKey(addDays(start, i)));
  switch (view) {
    case "day":
      return [dayKey(focus)];
    case "week":
      return span(startOfWeek(focus), 7);
    case "month":
      return monthGrid(focus.getFullYear(), focus.getMonth() + 1);
    case "quarter":
    case "year":
      return monthsSpan(viewMonths(view, focus));
  }
}

/** Jour mis en avant après avoir avancé (`delta` > 0) ou reculé d'une page. */
export function shiftFocus(view: ViewKind, focus: Date, delta: number): Date {
  switch (view) {
    case "day":
      return addDays(focus, delta);
    case "week":
      return addDays(focus, 7 * delta);
    case "month":
    case "quarter":
    case "year": {
      const months = { month: 1, quarter: 3, year: 12 }[view] * delta;
      // Rester dans le mois visé même si le jour n'y existe pas (31 → 30).
      const target = new Date(focus.getFullYear(), focus.getMonth() + months, 1);
      const last = new Date(target.getFullYear(), target.getMonth() + 1, 0).getDate();
      target.setDate(Math.min(focus.getDate(), last));
      return target;
    }
  }
}

const MINUTES_PER_DAY = 24 * 60;

export function startDate(e: CalEvent): Date {
  return startInstant(e.start);
}

export function endDate(e: CalEvent): Date {
  return startInstant(e.end);
}

/** Événement à placer dans la grille horaire (sinon : bandeau du haut). */
export function isTimed(e: CalEvent): boolean {
  return !isAllDay(e) && eventDays(e).length === 1;
}

export interface PlacedEvent {
  event: CalEvent;
  /** Minutes depuis minuit, bornées à la journée. */
  top: number;
  height: number;
  column: number;
  columns: number;
}

/**
 * Dispose les événements horaires d'une journée en colonnes : les
 * événements qui se chevauchent se partagent la largeur, comme dans
 * GNOME Calendar.
 */
export function layoutDay(events: CalEvent[], key: DayKey, minHeight = 20): PlacedEvent[] {
  const dayStart = parseDayKey(key).getTime();
  const items = events
    .filter((e) => e.status !== "cancelled" && isTimed(e) && eventDays(e)[0] === key)
    .map((event) => {
      const top = Math.max(0, (startDate(event).getTime() - dayStart) / 60000);
      const end = Math.min(MINUTES_PER_DAY, (endDate(event).getTime() - dayStart) / 60000);
      return { event, top, height: Math.max(minHeight, end - top), column: 0, columns: 1 };
    })
    .sort((a, b) => a.top - b.top || b.height - a.height);

  let cluster: PlacedEvent[] = [];
  let clusterEnd = -1;
  const columnEnds: number[] = [];
  const closeCluster = () => {
    for (const p of cluster) p.columns = columnEnds.length;
    cluster = [];
    columnEnds.length = 0;
  };
  for (const item of items) {
    if (item.top >= clusterEnd) closeCluster();
    let column = columnEnds.findIndex((end) => end <= item.top);
    if (column === -1) column = columnEnds.push(0) - 1;
    columnEnds[column] = item.top + item.height;
    item.column = column;
    cluster.push(item);
    clusterEnd = Math.max(clusterEnd, item.top + item.height);
  }
  closeCluster();
  return items;
}

const rangeTime = new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit" });

/** « 10:00 – 10:30 », ou « Journée entière ». */
export function formatRange(e: CalEvent): string {
  if (isAllDay(e)) return _("Journée entière");
  return pgettext("intervalle", "{start} – {end}", {
    start: rangeTime.format(startDate(e)),
    end: rangeTime.format(endDate(e)),
  });
}

/** Titre de la barre d'en-tête pour une vue. */
export function viewTitle(view: ViewKind, focus: Date): string {
  const fmt = (opts: Intl.DateTimeFormatOptions, d: Date) => new Intl.DateTimeFormat(locale, opts).format(d);
  switch (view) {
    case "month":
      return fmt({ month: "long", year: "numeric" }, focus);
    case "day":
      return fmt({ weekday: "long", day: "numeric", month: "long", year: "numeric" }, focus);
    case "week": {
      const start = startOfWeek(focus);
      const end = addDays(start, 6);
      const full: Intl.DateTimeFormatOptions = { day: "numeric", month: "short", year: "numeric" };
      // Le raccourci « 14 – 20 déc. 2026 » suppose le jour avant le mois ;
      // sinon (« Dec 14 – 20, 2026 »), Intl compose l'intervalle.
      const parts = new Intl.DateTimeFormat(locale, full).formatToParts(end).map((p) => p.type);
      if (parts.indexOf("day") > parts.indexOf("month")) {
        return new Intl.DateTimeFormat(locale, full).formatRange(start, end);
      }
      const sameMonth = start.getMonth() === end.getMonth();
      const left = fmt(sameMonth ? { day: "numeric" } : { day: "numeric", month: "short" }, start);
      return pgettext("intervalle", "{start} – {end}", { start: left, end: fmt(full, end) });
    }
    case "quarter": {
      const [first, , last] = viewMonths("quarter", focus);
      if (!first || !last) return "";
      const month = (m: { year: number; month: number }) => fmt({ month: "short" }, new Date(m.year, m.month - 1, 1));
      return _("{first} – {last} {year}", { first: month(first), last: month(last), year: first.year });
    }
    case "year":
      return String(focus.getFullYear());
  }
}
