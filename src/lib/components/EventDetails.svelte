<script lang="ts">
import { _, locale } from "../i18n";
import { descriptionHtml } from "../sanitize";
import type { CalEvent, Calendar, ConferenceKind } from "../types";
import Icon from "./Icon.svelte";

interface Props {
  event: CalEvent;
  calendar: Calendar | undefined;
  onClose: () => void;
  /** Ouvre un lien (visio ou lien de la description) dans le navigateur. */
  onOpen: (url: string) => void;
  /** Absent si l'agenda est en lecture seule. */
  onEdit?: (() => void) | undefined;
}

const { event, calendar, onClose, onOpen, onEdit }: Props = $props();

const html = $derived(event.description ? descriptionHtml(event.description) : null);

/** Les liens de la description s'ouvrent dans le navigateur, pas dans l'appli. */
function onDescriptionClick(e: MouseEvent) {
  const link = e.target instanceof Element ? e.target.closest("a") : null;
  if (!link) return;
  e.preventDefault();
  const href = link.getAttribute("href");
  if (href) onOpen(href);
}

/** Nom de l'outil de visio (`null` : outil inconnu). */
const conferenceApp: Record<ConferenceKind, string | null> = {
  google_meet: "Google Meet",
  zoom: "Zoom",
  teams: "Teams",
  jitsi: "Jitsi",
  webex: "Webex",
  other: null,
};

const joinLabel = $derived.by(() => {
  const app = event.conference ? conferenceApp[event.conference.kind] : null;
  return app ? _("Rejoindre {app}", { app }) : _("Rejoindre la visio");
});

const when = $derived.by(() => {
  const full = new Intl.DateTimeFormat(locale, { dateStyle: "full", timeStyle: "short" });
  const day = new Intl.DateTimeFormat(locale, { dateStyle: "full" });
  const time = new Intl.DateTimeFormat(locale, { timeStyle: "short" });
  if (event.start.kind === "all_day")
    return _("{date} · Journée entière", { date: day.format(new Date(`${event.start.date}T00:00`)) });
  const end = event.end.kind === "at" ? new Date(event.end.instant) : null;
  const start = new Date(event.start.instant);
  if (!end) return full.format(start);
  const sameDay = end.toDateString() === start.toDateString();
  return `${full.format(start)} – ${sameDay ? time.format(end) : full.format(end)}`;
});

let dialog: HTMLDialogElement | undefined = $state();
$effect(() => {
  dialog?.showModal();
});
</script>

<dialog bind:this={dialog} onclose={onClose} aria-labelledby="event-title" style:--cal-color={calendar?.color ?? "var(--accent)"}>
  <header>
    <h2 id="event-title">{event.title || _("(Sans titre)")}</h2>
    <span class="actions">
      {#if onEdit}
        <button onclick={onEdit}><Icon name="edit" />{_("Modifier")}</button>
      {/if}
      <button class="icon-only" aria-label={_("Fermer")} onclick={() => dialog?.close()}><Icon name="close" /></button>
    </span>
  </header>
  <p class="when">{when}</p>
  {#if calendar}
    <p class="calendar"><span class="swatch" aria-hidden="true"></span>{calendar.name}</p>
  {/if}
  {#if event.location}<p class="location"><Icon name="location" />{event.location}</p>{/if}
  {#if event.conference}
    <button class="pill join" onclick={() => event.conference && onOpen(event.conference.join_url)}>
      <Icon name="video" />
      {joinLabel}
    </button>
  {/if}
  {#if html !== null}
    <!-- HTML assaini par DOMPurify (sanitize.ts) : ni script, ni style, ni image. -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="description rich" onclick={onDescriptionClick}>{@html html}</div>
  {:else if event.description}
    <p class="description">{event.description}</p>
  {/if}
  {#if event.html_link}
    <p class="open-google">
      <button onclick={() => event.html_link && onOpen(event.html_link)}>{_("Ouvrir dans Google Agenda")} <Icon name="external" size={14} /></button>
    </p>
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

  .actions {
    display: flex;
    gap: 2px;
    flex: none;
  }

  p {
    margin: 8px 0;
  }

  .location {
    display: flex;
    align-items: center;
    gap: 8px;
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
    max-height: 40vh;
    overflow-y: auto;
    overflow-wrap: anywhere;
  }

  .description.rich {
    white-space: normal;
  }

  .description :global(a) {
    color: var(--accent);
  }

  .description :global(ul),
  .description :global(ol) {
    padding-left: 20px;
  }

  .open-google button {
    padding: 4px 0;
    color: var(--accent);
    font-size: 13px;
  }

  .open-google button:hover {
    background: none;
    text-decoration: underline;
  }
</style>
