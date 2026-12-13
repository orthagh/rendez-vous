// Données fictives, relatives à aujourd'hui, pour travailler l'interface
// hors de Tauri.

import { addDays, dayKey } from "./dates";
import type { CalEvent, Calendar } from "./types";

export function demoCalendars(): Calendar[] {
  const cal = (id: string, name: string, color: string, account: string): Calendar => ({
    id,
    account_id: account,
    name,
    color,
    access_role: id === "femme" ? "reader" : "owner",
    primary: id === "perso",
    visible: true,
    default_reminders: [10],
  });
  return [
    cal("pro", "Travail", "#3584e4", "pro@example.com"),
    cal("perso", "Perso", "#33d17a", "moi@example.com"),
    cal("femme", "Agenda de ma femme", "#c061cb", "moi@example.com"),
  ];
}

export function demoEvents(today: Date): CalEvent[] {
  const at = (offsetDays: number, h: number, m = 0) => {
    const d = addDays(today, offsetDays);
    d.setHours(h, m, 0, 0);
    return { kind: "at" as const, instant: d.toISOString() };
  };
  const allDay = (offsetDays: number) => ({ kind: "all_day" as const, date: dayKey(addDays(today, offsetDays)) });
  const base = {
    description: null,
    location: null,
    status: "confirmed" as const,
    conference: null,
    html_link: null,
  };
  return [
    {
      ...base,
      id: "1",
      calendar_id: "pro",
      title: "Point hebdo équipe",
      start: at(1, 10),
      end: at(1, 10, 30),
      conference: { kind: "google_meet", join_url: "https://meet.google.com/abc-defg-hij" },
    },
    {
      ...base,
      id: "2",
      calendar_id: "perso",
      title: "Dentiste",
      start: at(1, 17, 30),
      end: at(1, 18),
      location: "Cabinet du centre",
    },
    { ...base, id: "3", calendar_id: "femme", title: "Yoga", start: at(2, 19), end: at(2, 20) },
    { ...base, id: "4", calendar_id: "perso", title: "Week-end chez les parents", start: allDay(4), end: allDay(6) },
    {
      ...base,
      id: "5",
      calendar_id: "pro",
      title: "Revue sécurité",
      start: at(-2, 14),
      end: at(-2, 15),
      conference: { kind: "google_meet", join_url: "https://meet.google.com/xyz-abcd-efg" },
    },
  ];
}
