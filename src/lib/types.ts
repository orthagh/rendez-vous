// Miroir des types sérialisés par `rdv-core` (serde).

export type AccessRole = "owner" | "writer" | "reader" | "free_busy_reader";

export interface Calendar {
  id: string;
  account_id: string;
  name: string;
  color: string;
  access_role: AccessRole;
  primary: boolean;
  visible: boolean;
  default_reminders: number[];
}

export type EventTime = { kind: "all_day"; date: string } | { kind: "at"; instant: string; tz?: string };

export type ConferenceKind = "google_meet" | "zoom" | "teams" | "jitsi" | "webex" | "other";

export interface Conference {
  kind: ConferenceKind;
  join_url: string;
}

export type EventKind = "default" | "working_location" | "out_of_office" | "focus_time";

export interface CalEvent {
  id: string;
  calendar_id: string;
  title: string;
  description: string | null;
  location: string | null;
  start: EventTime;
  end: EventTime;
  status: "confirmed" | "tentative" | "cancelled";
  /** Lieu de travail (« Bureau », « Domicile »), absence, concentration. */
  kind?: EventKind;
  conference: Conference | null;
  html_link: string | null;
  /** Renseigné pour une occurrence d'un événement récurrent. */
  recurring_event_id?: string | null;
}

/** Champs envoyés pour créer ou modifier un événement. */
export interface EventInput {
  calendar_id: string;
  title: string;
  description: string | null;
  location: string | null;
  start: EventTime;
  end: EventTime;
  add_video_conference: boolean;
}

export interface Account {
  id: string;
  provider: "google";
  email: string;
  label: string;
  needs_reauth: boolean;
}

export interface SyncStatus {
  running: boolean;
  last_success: string | null;
  errors: string[];
  needs_reauth: string[];
}

export interface GoogleSetup {
  configured: boolean;
  client_file: string;
}
