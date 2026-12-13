<script lang="ts">
import type { CalEvent, Calendar, ConferenceKind } from "../types";

interface Props {
  event: CalEvent;
  calendar: Calendar | undefined;
  onClose: () => void;
  onJoin: (url: string) => void;
}

const { event, calendar, onClose, onJoin }: Props = $props();

const conferenceLabel: Record<ConferenceKind, string> = {
  google_meet: "Google Meet",
  zoom: "Zoom",
  teams: "Teams",
  jitsi: "Jitsi",
  webex: "Webex",
  other: "la visio",
};

const when = $derived.by(() => {
  const full = new Intl.DateTimeFormat("fr-FR", { dateStyle: "full", timeStyle: "short" });
  const day = new Intl.DateTimeFormat("fr-FR", { dateStyle: "full" });
  const time = new Intl.DateTimeFormat("fr-FR", { timeStyle: "short" });
  if (event.start.kind === "all_day") return `${day.format(new Date(`${event.start.date}T00:00`))} · Journée entière`;
  const end = event.end.kind === "at" ? time.format(new Date(event.end.instant)) : "";
  return `${full.format(new Date(event.start.instant))} – ${end}`;
});

let dialog: HTMLDialogElement | undefined = $state();
$effect(() => {
  dialog?.showModal();
});
</script>

<dialog bind:this={dialog} onclose={onClose} aria-labelledby="event-title" style:--cal-color={calendar?.color ?? "var(--accent)"}>
  <header>
    <h2 id="event-title">{event.title || "(Sans titre)"}</h2>
    <button aria-label="Fermer" onclick={() => dialog?.close()}>✕</button>
  </header>
  <p class="when">{when}</p>
  {#if calendar}
    <p class="calendar"><span class="swatch" aria-hidden="true"></span>{calendar.name}</p>
  {/if}
  {#if event.location}<p>📍 {event.location}</p>{/if}
  {#if event.conference}
    <button class="pill join" onclick={() => event.conference && onJoin(event.conference.join_url)}>
      Rejoindre {conferenceLabel[event.conference.kind]}
    </button>
  {/if}
  {#if event.description}
    <!-- Texte brut : le HTML des descriptions sera assaini (DOMPurify) au M1. -->
    <p class="description">{event.description}</p>
  {/if}
</dialog>

<style>
  dialog {
    width: min(420px, calc(100vw - 32px));
    border: none;
    border-top: 6px solid var(--cal-color);
    border-radius: var(--radius);
    padding: 16px 20px 20px;
    background: var(--view-bg);
    color: var(--fg);
    box-shadow: var(--shadow);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.25);
  }

  header {
    display: flex;
    justify-content: space-between;
    align-items: start;
    gap: 8px;
  }

  h2 {
    margin: 0;
    font-size: 18px;
  }

  p {
    margin: 8px 0;
  }

  .when::first-letter {
    text-transform: uppercase;
  }

  .calendar {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--fg-dim);
  }

  .swatch {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--cal-color);
  }

  .join {
    margin: 8px 0;
    padding: 8px 16px;
  }

  .description {
    white-space: pre-wrap;
    color: var(--fg-dim);
  }
</style>
