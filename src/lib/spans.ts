import { type DayKey, eventDays, parseDayKey } from "./dates";
import { locale } from "./i18n";
import type { CalEvent } from "./types";

/** Morceau d'un événement sur une ligne de jours (une semaine). */
export interface SpanBar {
  event: CalEvent;
  /** Indice du premier jour couvert dans `days`. */
  start: number;
  /** Nombre de jours couverts sur cette ligne. */
  span: number;
  /** Rang vertical dans la ligne (0 en haut). */
  lane: number;
  /** L'événement commence avant ce morceau (semaine précédente, hors vue). */
  continuesBefore: boolean;
  /** L'événement continue après ce morceau. */
  continuesAfter: boolean;
}

/**
 * Dispose des événements en barres continues sur les jours `days`, comme
 * Google Agenda : une barre par événement et par ligne de `rowLength` jours
 * (7 pour une grille mensuelle), rangées sans chevauchement, les plus tôt et
 * les plus longues en haut.
 */
export function spanBars(events: CalEvent[], days: DayKey[], rowLength = days.length): SpanBar[] {
  const index = new Map(days.map((key, i) => [key, i]));
  const pieces: Omit<SpanBar, "lane">[] = [];
  for (const event of events) {
    if (event.status === "cancelled") continue;
    const covered = eventDays(event);
    const at = covered.map((key) => index.get(key)).filter((i): i is number => i !== undefined);
    if (at.length === 0) continue;
    const first = covered[0] === days[at[0] ?? 0];
    const last = covered.at(-1) === days[at.at(-1) ?? 0];
    // Coupé en fin de ligne.
    let start = at[0] ?? 0;
    for (let k = 1; k <= at.length; k++) {
      const i = at[k];
      const prev = at[k - 1] ?? 0;
      if (i === undefined || i !== prev + 1 || Math.floor(i / rowLength) !== Math.floor(prev / rowLength)) {
        pieces.push({
          event,
          start,
          span: prev - start + 1,
          continuesBefore: start !== at[0] || !first,
          continuesAfter: i !== undefined || !last,
        });
        if (i !== undefined) start = i;
      }
    }
  }
  pieces.sort((a, b) => a.start - b.start || b.span - a.span || a.event.title.localeCompare(b.event.title));
  // Rangs : par ligne, le premier libre.
  const lanesByRow = new Map<number, number[]>();
  return pieces.map((p) => {
    const row = Math.floor(p.start / rowLength);
    const ends = lanesByRow.get(row) ?? [];
    lanesByRow.set(row, ends);
    let lane = ends.findIndex((end) => end <= p.start);
    if (lane === -1) lane = ends.push(0) - 1;
    ends[lane] = p.start + p.span;
    return { ...p, lane };
  });
}

const dateFmt = new Intl.DateTimeFormat(locale, { day: "numeric", month: "long" });

/** Jours couverts, en clair : « 17 décembre », « 17 – 19 décembre ». */
export function spanDates(event: CalEvent): string {
  const covered = eventDays(event);
  const first = parseDayKey(covered[0] ?? "");
  const last = parseDayKey(covered.at(-1) ?? "");
  return dateFmt.formatRange(first, last);
}
