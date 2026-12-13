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
    // Sur plusieurs jours : une barre continue, coupée en fin de semaine.
    { ...base, id: "conges", calendar_id: "perso", title: "Congés", start: allDay(9), end: allDay(14) },
    { ...base, id: "salon", calendar_id: "pro", title: "Salon à Lyon", start: at(10, 9), end: at(11, 17) },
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
    // Une semaine bien remplie, pour la capture et les essais d'affichage.
    ...[2, 3, 4, 5].map((d) => ({
      ...base,
      id: `standup-${d}`,
      calendar_id: "pro",
      title: "Stand-up",
      start: at(d, 9, 15),
      end: at(d, 9, 30),
      conference: { kind: "google_meet" as const, join_url: "https://meet.google.com/std-upxx-abc" },
    })),
    {
      ...base,
      id: "7",
      calendar_id: "perso",
      title: "Déjeuner avec Claire",
      start: at(2, 12, 30),
      end: at(2, 13, 45),
      location: "Le Petit Zinc",
    },
    { ...base, id: "8", calendar_id: "pro", title: "Revue de code", start: at(2, 14), end: at(2, 15, 30) },
    {
      ...base,
      id: "9",
      calendar_id: "pro",
      title: "Entretien candidat",
      start: at(3, 10, 30),
      end: at(3, 11, 30),
      conference: { kind: "google_meet", join_url: "https://meet.google.com/ent-reti-enx" },
    },
    {
      ...base,
      id: "10",
      calendar_id: "pro",
      title: "Comité produit",
      start: at(3, 14, 30),
      end: at(3, 16),
      location: "Salle Rivoli",
    },
    { ...base, id: "11", calendar_id: "perso", title: "Piscine", start: at(3, 18, 30), end: at(3, 19, 30) },
    {
      ...base,
      id: "12",
      calendar_id: "pro",
      title: "Présentation client",
      start: at(4, 10),
      end: at(4, 11, 30),
      conference: { kind: "google_meet", join_url: "https://meet.google.com/dem-ocli-ent" },
    },
    { ...base, id: "13", calendar_id: "femme", title: "Sortie d'école", start: at(4, 16, 30), end: at(4, 17) },
    {
      ...base,
      id: "14",
      calendar_id: "pro",
      title: "Point avec Marc",
      start: at(5, 15),
      end: at(5, 15, 30),
      conference: { kind: "google_meet", join_url: "https://meet.google.com/one-onon-exx" },
    },
    { ...base, id: "15", calendar_id: "pro", title: "Apéro d'équipe", start: at(5, 18), end: at(5, 20) },
    { ...base, id: "16", calendar_id: "femme", title: "Marché", start: at(6, 10), end: at(6, 11) },
    { ...base, id: "17", calendar_id: "perso", title: "Course à pied", start: at(7, 9), end: at(7, 10) },
    { ...base, id: "18", calendar_id: "femme", title: "Cinéma", start: at(6, 20, 30), end: at(6, 22, 30) },
  ];
}
