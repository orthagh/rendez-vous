// Accès aux données : commandes Tauri dans l'appli, données de démo dans un
// navigateur (développement de l'interface, tests E2E).

import { invoke, isTauri } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { demoCalendars, demoEvents } from "./demo";
import type { CalEvent, Calendar } from "./types";

export interface Backend {
  readonly demo: boolean;
  calendars(): Promise<Calendar[]>;
  eventsBetween(from: Date, to: Date): Promise<CalEvent[]>;
  setCalendarVisible(id: string, visible: boolean): Promise<void>;
  /** Ouvre une visio dans le navigateur par défaut (HTTPS uniquement). */
  openJoinUrl(url: string): Promise<void>;
}

function assertHttps(url: string): void {
  if (new URL(url).protocol !== "https:") throw new Error(`Lien refusé : ${url}`);
}

const tauriBackend: Backend = {
  demo: false,
  calendars: () => invoke<Calendar[]>("calendars"),
  eventsBetween: (from, to) => invoke<CalEvent[]>("events_between", { from: from.toISOString(), to: to.toISOString() }),
  setCalendarVisible: (id, visible) => invoke("set_calendar_visible", { id, visible }),
  openJoinUrl: async (url) => {
    assertHttps(url);
    await openUrl(url);
  },
};

function demoBackend(): Backend {
  const calendars = demoCalendars();
  const events = demoEvents(new Date());
  return {
    demo: true,
    calendars: async () => structuredClone(calendars),
    eventsBetween: async () => structuredClone(events),
    setCalendarVisible: async (id, visible) => {
      const cal = calendars.find((c) => c.id === id);
      if (cal) cal.visible = visible;
    },
    openJoinUrl: async (url) => {
      assertHttps(url);
      window.open(url, "_blank", "noopener,noreferrer");
    },
  };
}

export const backend: Backend = isTauri() ? tauriBackend : demoBackend();
