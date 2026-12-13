// Accès aux données : commandes Tauri dans l'appli, données de démo dans un
// navigateur (développement de l'interface, tests E2E).

import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { endDate, startDate } from "./dates";
import { demoAccounts, demoCalendars, demoEvents } from "./demo";
import { _ } from "./i18n";
import type { Account, CalEvent, Calendar, EventInput, GoogleSetup, SyncStatus } from "./types";

export interface Backend {
  readonly demo: boolean;
  accounts(): Promise<Account[]>;
  googleSetup(): Promise<GoogleSetup>;
  openConfigDir(): Promise<void>;
  /** Ouvre le navigateur et attend la connexion (jusqu'à 5 minutes). */
  addGoogleAccount(): Promise<Account>;
  cancelLogin(): Promise<void>;
  removeAccount(id: string): Promise<void>;
  syncNow(): Promise<SyncStatus>;
  syncStatus(): Promise<SyncStatus>;
  calendars(): Promise<Calendar[]>;
  eventsBetween(from: Date, to: Date): Promise<CalEvent[]>;
  /** Recherche dans le titre, le lieu et la description (cache local). */
  searchEvents(query: string): Promise<CalEvent[]>;
  setCalendarVisible(id: string, visible: boolean): Promise<void>;
  createEvent(input: EventInput): Promise<CalEvent>;
  updateEvent(id: string, input: EventInput): Promise<CalEvent>;
  deleteEvent(calendarId: string, id: string): Promise<void>;
  /** Ouvre un lien (visio, description) dans le navigateur par défaut. */
  openExternal(url: string): Promise<void>;
  /** Abonnements aux événements du moteur ; renvoient la désinscription. */
  onSyncStatus(cb: (status: SyncStatus) => void): Promise<() => void>;
  onDataChanged(cb: () => void): Promise<() => void>;
  /** Clic sur une notification de rappel : début de l'événement (ISO 8601). */
  onReminderOpen(cb: (start: string) => void): Promise<() => void>;
  /** Version téléchargée et prête à installer, s'il y en a une. */
  pendingUpdate(): Promise<string | null>;
  /** Installe la version prête et relance l'appli. */
  installUpdate(): Promise<void>;
  onUpdateReady(cb: (version: string) => void): Promise<() => void>;
  /** Téléchargement en cours : progression entre 0 et 1, null si inconnue. */
  onUpdateProgress(cb: (version: string, progress: number | null) => void): Promise<() => void>;
  /** Langue des textes produits côté Rust (notifications). */
  setLanguage(lang: string): Promise<void>;
}

/** Seuls les liens web sont ouverts : pas de `file:`, `javascript:`… */
export function isSafeExternal(url: string): boolean {
  try {
    const { protocol } = new URL(url);
    return protocol === "https:" || protocol === "http:";
  } catch {
    return false;
  }
}

function assertSafe(url: string): void {
  if (!isSafeExternal(url)) throw new Error(_("Lien refusé : {url}", { url }));
}

const tauriBackend: Backend = {
  demo: false,
  accounts: () => invoke<Account[]>("accounts"),
  googleSetup: () => invoke<GoogleSetup>("google_setup"),
  openConfigDir: () => invoke("open_config_dir"),
  addGoogleAccount: () => invoke<Account>("add_google_account"),
  cancelLogin: () => invoke("cancel_login"),
  removeAccount: (id) => invoke("remove_account", { id }),
  syncNow: () => invoke<SyncStatus>("sync_now"),
  syncStatus: () => invoke<SyncStatus>("sync_status"),
  calendars: () => invoke<Calendar[]>("calendars"),
  eventsBetween: (from, to) => invoke<CalEvent[]>("events_between", { from: from.toISOString(), to: to.toISOString() }),
  searchEvents: (query) => invoke<CalEvent[]>("search_events", { query }),
  setCalendarVisible: (id, visible) => invoke("set_calendar_visible", { id, visible }),
  createEvent: (input) => invoke<CalEvent>("create_event", { input }),
  updateEvent: (id, input) => invoke<CalEvent>("update_event", { id, input }),
  deleteEvent: (calendarId, id) => invoke("delete_event", { calendarId, id }),
  openExternal: async (url) => {
    assertSafe(url);
    await openUrl(url);
  },
  onSyncStatus: (cb) => listen<SyncStatus>("sync-status", (e) => cb(e.payload)),
  onDataChanged: (cb) => listen("data-changed", () => cb()),
  onReminderOpen: (cb) => listen<string>("reminder-open", (e) => cb(e.payload)),
  pendingUpdate: () => invoke<string | null>("pending_update"),
  setLanguage: (lang) => invoke<void>("set_language", { lang }),
  installUpdate: () => invoke<void>("install_update"),
  onUpdateReady: (cb) => listen<{ version: string }>("update-ready", (e) => cb(e.payload.version)),
  onUpdateProgress: (cb) =>
    listen<{ version: string; progress: number | null }>("update-progress", (e) =>
      cb(e.payload.version, e.payload.progress),
    ),
};

/** Minuscules sans accents, comme la recherche côté Rust. */
export function searchKey(text: string): string {
  return text
    .toLowerCase()
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .replaceAll("œ", "oe")
    .replaceAll("æ", "ae");
}

function demoBackend(): Backend {
  const param = new URLSearchParams(location.search).get("update");
  const demoUpdate = param === null ? null : param === "download" ? "download" : "ready";
  const readyListeners: ((version: string) => void)[] = [];
  const calendars = demoCalendars();
  let events = demoEvents(new Date());
  let nextId = 100;
  const fromInput = (id: string, input: EventInput): CalEvent => ({
    id,
    calendar_id: input.calendar_id,
    title: input.title,
    description: input.description,
    location: input.location,
    start: input.start,
    end: input.end,
    status: "confirmed",
    conference: input.add_video_conference
      ? { kind: "google_meet", join_url: "https://meet.google.com/new-demo-call" }
      : null,
    html_link: null,
  });
  let accounts = demoAccounts();
  const status: SyncStatus = { running: false, last_success: new Date().toISOString(), errors: [], needs_reauth: [] };
  return {
    demo: true,
    accounts: async () => structuredClone(accounts),
    googleSetup: async () => ({ configured: true, client_file: "(démo)" }),
    openConfigDir: async () => {},
    addGoogleAccount: async () => {
      throw new Error(_("Connexion indisponible en mode démo."));
    },
    cancelLogin: async () => {},
    removeAccount: async (id) => {
      accounts = accounts.filter((a) => a.id !== id);
    },
    syncNow: async () => structuredClone(status),
    syncStatus: async () => structuredClone(status),
    calendars: async () => structuredClone(calendars.filter((c) => accounts.some((a) => a.id === c.account_id))),
    eventsBetween: async (from, to) => structuredClone(events.filter((e) => startDate(e) < to && endDate(e) > from)),
    searchEvents: async (query) => {
      const needle = searchKey(query.trim());
      if (!needle) return [];
      const text = (e: CalEvent) => searchKey([e.title, e.location, e.description].filter(Boolean).join("\n"));
      return structuredClone(events.filter((e) => text(e).includes(needle)));
    },
    setCalendarVisible: async (id, visible) => {
      const cal = calendars.find((c) => c.id === id);
      if (cal) cal.visible = visible;
    },
    createEvent: async (input) => {
      const event = fromInput(String(nextId++), input);
      events = [...events, event];
      return structuredClone(event);
    },
    updateEvent: async (id, input) => {
      const previous = events.find((e) => e.id === id && e.calendar_id === input.calendar_id);
      const event = { ...fromInput(id, input), conference: previous?.conference ?? null };
      events = events.map((e) => (e === previous ? event : e));
      return structuredClone(event);
    },
    deleteEvent: async (calendarId, id) => {
      events = events.filter((e) => !(e.id === id && e.calendar_id === calendarId));
    },
    openExternal: async (url) => {
      assertSafe(url);
      window.open(url, "_blank", "noopener,noreferrer");
    },
    onSyncStatus: async () => () => {},
    onDataChanged: async () => () => {},
    onReminderOpen: async () => () => {},
    // « ?update » dans l'adresse : simuler une mise à jour prête ;
    // « ?update=download » : la simuler en cours de téléchargement.
    pendingUpdate: async () => (demoUpdate === "ready" ? "9.9.9" : null),
    installUpdate: async () => {},
    setLanguage: async () => {},
    onUpdateReady: async (cb) => {
      readyListeners.push(cb);
      return () => {};
    },
    onUpdateProgress: async (cb) => {
      if (demoUpdate !== "download") return () => {};
      let progress = 0;
      const timer = setInterval(() => {
        progress = Math.min(1, progress + 0.04);
        cb("9.9.9", progress);
        if (progress >= 1) {
          clearInterval(timer);
          for (const ready of readyListeners) ready("9.9.9");
        }
      }, 120);
      return () => clearInterval(timer);
    },
  };
}

export const backend: Backend = isTauri() ? tauriBackend : demoBackend();
