// Données fictives, relatives à aujourd'hui, pour travailler l'interface
// hors de Tauri.

import { addDays, dayKey } from "./dates";
import type { Account, CalEvent, Calendar } from "./types";

export function demoAccounts(): Account[] {
  const account = (email: string, label: string): Account => ({
    id: email,
    provider: "google",
    email,
    label,
    needs_reauth: false,
  });
  return [account("pro@example.com", "pro@example.com"), account("moi@example.com", "moi@example.com")];
}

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
    // Lieux de travail, affichés discrètement comme dans Google Agenda.
    ...[0, 1, 2, 3, 4, 5].map((d) => ({
      ...base,
      id: `lieu-${d}`,
      calendar_id: "pro",
      // Deux jours de suite au même lieu : une seule bande continue.
      title: d === 2 || d === 3 ? "Domicile" : "Bureau",
      kind: "working_location" as const,
      start: allDay(d),
      end: allDay(d + 1),
    })),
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
    {
      ...base,
      id: "6",
      calendar_id: "pro",
      title: "Atelier planification",
      start: at(1, 9, 30),
      end: at(1, 11),
      description:
        'Ordre du jour :<br><ul><li>bilan du sprint</li><li>priorités</li></ul><a href="https://example.com/doc">Document de travail</a><img src="https://example.com/pixel.png" onerror="alert(1)">',
    },
  ];
}
