// Formulaire d'édition d'un événement ⇄ données envoyées au moteur.
// Dates et heures du formulaire sont locales ; une journée entière se
// saisit avec son dernier jour inclus (Google attend une fin exclusive).

import { addDays, dayKey, endDate, parseDayKey, startDate } from "./dates";
import { _ } from "./i18n";
import type { CalEvent, EventInput } from "./types";

export interface EventForm {
  calendar_id: string;
  title: string;
  description: string;
  location: string;
  allDay: boolean;
  /** « AAAA-MM-JJ » */
  startDate: string;
  /** « HH:MM » */
  startTime: string;
  endDate: string;
  endTime: string;
  meet: boolean;
}

const pad = (n: number) => String(n).padStart(2, "0");
const timeOf = (d: Date) => `${pad(d.getHours())}:${pad(d.getMinutes())}`;

/** Instant local d'une date et d'une heure du formulaire. */
export function localInstant(date: string, time: string): Date {
  const day = parseDayKey(date);
  const [h = 0, m = 0] = time.split(":").map(Number);
  day.setHours(h, m, 0, 0);
  return day;
}

/** Nouveau brouillon d'une heure commençant à `start`. */
export function newForm(start: Date, calendarId: string, durationMinutes = 60): EventForm {
  const end = new Date(start.getTime() + durationMinutes * 60_000);
  return {
    calendar_id: calendarId,
    title: "",
    description: "",
    location: "",
    allDay: false,
    startDate: dayKey(start),
    startTime: timeOf(start),
    endDate: dayKey(end),
    endTime: timeOf(end),
    meet: false,
  };
}

export function formFromEvent(e: CalEvent): EventForm {
  const start = startDate(e);
  const end = endDate(e);
  const allDay = e.start.kind === "all_day";
  return {
    calendar_id: e.calendar_id,
    title: e.title,
    description: e.description ?? "",
    location: e.location ?? "",
    allDay,
    startDate: dayKey(start),
    startTime: allDay ? "09:00" : timeOf(start),
    // Fin exclusive → dernier jour inclus.
    endDate: dayKey(allDay ? addDays(end, -1) : end),
    endTime: allDay ? "10:00" : timeOf(end),
    meet: false,
  };
}

export function formToInput(form: EventForm): EventInput {
  const tz = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const blank = (s: string) => (s.trim() === "" ? null : s);
  return {
    calendar_id: form.calendar_id,
    title: form.title.trim(),
    description: blank(form.description),
    location: blank(form.location),
    start: form.allDay
      ? { kind: "all_day", date: form.startDate }
      : { kind: "at", instant: localInstant(form.startDate, form.startTime).toISOString(), tz },
    end: form.allDay
      ? { kind: "all_day", date: dayKey(addDays(parseDayKey(form.endDate), 1)) }
      : { kind: "at", instant: localInstant(form.endDate, form.endTime).toISOString(), tz },
    add_video_conference: form.meet,
  };
}

/** Message d'erreur du formulaire, ou `null` s'il est valide. */
export function formError(form: EventForm): string | null {
  if (!form.calendar_id) return _("Choisis un agenda.");
  if (!form.startDate || !form.endDate) return _("Indique les dates.");
  if (form.allDay) {
    return form.endDate < form.startDate ? _("Le dernier jour précède le premier.") : null;
  }
  const start = localInstant(form.startDate, form.startTime);
  const end = localInstant(form.endDate, form.endTime);
  return end <= start ? _("La fin doit être après le début.") : null;
}

/** Décale la fin pour garder la durée quand le début change. */
export function moveStart(form: EventForm, startDate: string, startTime: string): EventForm {
  if (form.allDay) {
    const span = parseDayKey(form.endDate).getTime() - parseDayKey(form.startDate).getTime();
    const end = new Date(parseDayKey(startDate).getTime() + span);
    return { ...form, startDate, endDate: dayKey(end) };
  }
  const duration =
    localInstant(form.endDate, form.endTime).getTime() - localInstant(form.startDate, form.startTime).getTime();
  const end = new Date(localInstant(startDate, startTime).getTime() + Math.max(duration, 0));
  return { ...form, startDate, startTime, endDate: dayKey(end), endTime: timeOf(end) };
}

/** Prochaine demi-heure pleine. */
export function nextHalfHour(now = new Date()): Date {
  const d = new Date(now);
  d.setSeconds(0, 0);
  d.setMinutes(d.getMinutes() < 30 ? 30 : 60);
  return d;
}
