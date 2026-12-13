import { type DayKey, eventsByDay } from "./dates";
import { _ } from "./i18n";
import type { CalEvent } from "./types";

/** Suite de jours consécutifs au même lieu de travail (« Bureau », « Domicile »). */
export interface PlaceRun {
  event: CalEvent;
  title: string;
  /** Indice du premier jour dans `days`. */
  start: number;
  /** Nombre de jours couverts. */
  span: number;
}

/** Icône d'un lieu de travail d'après son libellé (français, anglais, portugais). */
export function placeIcon(title: string): "home" | "building" {
  return /domicile|maison|home|t[ée]l[ée]travail|remote|\bcasa\b|remoto|tele ?trabalho/i.test(title)
    ? "home"
    : "building";
}

/**
 * Regroupe les lieux de travail des jours `days` en bandes continues, comme
 * Google Agenda : deux jours voisins au même lieu forment une seule bande.
 * `rowLength` coupe les bandes en fin de ligne (7 pour une grille mensuelle).
 */
export function placeRuns(events: CalEvent[], days: DayKey[], rowLength = days.length): PlaceRun[] {
  const byDay = eventsByDay(
    events.filter((e) => e.kind === "working_location" && e.status !== "cancelled"),
    days,
  );
  const runs: PlaceRun[] = [];
  days.forEach((key, i) => {
    const event = byDay.get(key)?.[0];
    if (!event) return;
    const title = event.title.trim() || _("Lieu de travail");
    const last = runs.at(-1);
    const sameRow = Math.floor(i / rowLength) === Math.floor((i - 1) / rowLength);
    if (last && sameRow && last.start + last.span === i && last.title.toLowerCase() === title.toLowerCase()) {
      last.span += 1;
    } else {
      runs.push({ event, title, start: i, span: 1 });
    }
  });
  return runs;
}
