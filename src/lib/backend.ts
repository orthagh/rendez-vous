// Accès aux données : commandes Tauri dans l'appli, données de démo dans un
// navigateur (développement de l'interface, tests E2E).

import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { endDate, startDate } from "./dates";
import { demoAccounts, demoCalendars, demoEvents } from "./demo";
import type { Account, CalEvent, Calendar, GoogleSetup, SyncStatus } from "./types";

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
  setCalendarVisible(id: string, visible: boolean): Promise<void>;
  /** Ouvre un lien (visio, description) dans le navigateur par défaut. */
  openExternal(url: string): Promise<void>;
  /** Abonnements aux événements du moteur ; renvoient la désinscription. */
  onSyncStatus(cb: (status: SyncStatus) => void): Promise<() => void>;
  onDataChanged(cb: () => void): Promise<() => void>;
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
  if (!isSafeExternal(url)) throw new Error(`Lien refusé : ${url}`);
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
  setCalendarVisible: (id, visible) => invoke("set_calendar_visible", { id, visible }),
  openExternal: async (url) => {
    assertSafe(url);
    await openUrl(url);
  },
  onSyncStatus: (cb) => listen<SyncStatus>("sync-status", (e) => cb(e.payload)),
  onDataChanged: (cb) => listen("data-changed", () => cb()),
};

function demoBackend(): Backend {
  const calendars = demoCalendars();
  const events = demoEvents(new Date());
  let accounts = demoAccounts();
  const status: SyncStatus = { running: false, last_success: new Date().toISOString(), errors: [], needs_reauth: [] };
  return {
    demo: true,
    accounts: async () => structuredClone(accounts),
    googleSetup: async () => ({ configured: true, client_file: "(démo)" }),
    openConfigDir: async () => {},
    addGoogleAccount: async () => {
      throw new Error("Connexion indisponible en mode démo.");
    },
    cancelLogin: async () => {},
    removeAccount: async (id) => {
      accounts = accounts.filter((a) => a.id !== id);
    },
    syncNow: async () => structuredClone(status),
    syncStatus: async () => structuredClone(status),
    calendars: async () => structuredClone(calendars.filter((c) => accounts.some((a) => a.id === c.account_id))),
    eventsBetween: async (from, to) => structuredClone(events.filter((e) => startDate(e) < to && endDate(e) > from)),
    setCalendarVisible: async (id, visible) => {
      const cal = calendars.find((c) => c.id === id);
      if (cal) cal.visible = visible;
    },
    openExternal: async (url) => {
      assertSafe(url);
      window.open(url, "_blank", "noopener,noreferrer");
    },
    onSyncStatus: async () => () => {},
    onDataChanged: async () => () => {},
  };
}

export const backend: Backend = isTauri() ? tauriBackend : demoBackend();
