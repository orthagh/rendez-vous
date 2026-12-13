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

export interface CalEvent {
  id: string;
  calendar_id: string;
  title: string;
  description: string | null;
  location: string | null;
  start: EventTime;
  end: EventTime;
  status: "confirmed" | "tentative" | "cancelled";
  conference: Conference | null;
  html_link: string | null;
}
