<script lang="ts">
import { type DayKey, dayKey, eventKey, eventsByDay, formatRange, isTimed, layoutDay, parseDayKey } from "../dates";
import type { CalEvent } from "../types";
import Icon from "./Icon.svelte";

interface Props {
  days: DayKey[];
  events: CalEvent[];
  colorOf: Map<string, string>;
  onSelect: (e: CalEvent) => void;
  onOpenDay: (key: DayKey) => void;
  /** Clic ou glisser dans une plage libre : nouvel événement sur ce créneau. */
  onCreate: (start: Date, end?: Date) => void;
}

const { days, events, colorOf, onSelect, onOpenDay, onCreate }: Props = $props();

/** Pas du glisser, en minutes. */
const SNAP = 15;
/** Créneau en cours de tracé : jour, minute d'ancrage, minute courante. */
let drag = $state<{ key: DayKey; anchor: number; current: number; moved: boolean } | null>(null);

function minuteAt(e: PointerEvent, column: HTMLElement): number {
  const y = e.clientY - column.getBoundingClientRect().top;
  return Math.max(0, Math.min(24 * 60, Math.round(((y / HOUR) * 60) / SNAP) * SNAP));
}

function startDrag(e: PointerEvent, key: DayKey) {
  if (e.button !== 0 || e.target !== e.currentTarget) return;
  const column = e.currentTarget as HTMLElement;
  column.setPointerCapture(e.pointerId);
  // Ancrage au quart d'heure inférieur.
  const y = e.clientY - column.getBoundingClientRect().top;
  const anchor = Math.min(24 * 60 - SNAP, Math.floor(((y / HOUR) * 60) / SNAP) * SNAP);
  drag = { key, anchor, current: anchor + SNAP, moved: false };
}

function moveDrag(e: PointerEvent) {
  if (!drag) return;
  const minute = minuteAt(e, e.currentTarget as HTMLElement);
  // Toujours au moins un pas, vers le haut comme vers le bas.
  const current = minute <= drag.anchor ? Math.min(minute, drag.anchor) : Math.max(minute, drag.anchor + SNAP);
  if (current !== drag.current) drag = { ...drag, current, moved: true };
}

function endDrag() {
  if (!drag) return;
  const { key, anchor, current, moved } = drag;
  drag = null;
  const at = (minutes: number) => {
    const d = parseDayKey(key);
    d.setMinutes(minutes);
    return d;
  };
  if (!moved) {
    // Simple clic : la demi-heure cliquée, durée par défaut.
    onCreate(at(Math.floor(anchor / 30) * 30));
    return;
  }
  const [from, to] = current < anchor ? [current, anchor + SNAP] : [anchor, current];
  onCreate(at(from), at(to));
}

const draftRange = $derived.by(() => {
  if (!drag?.moved) return null;
  const [from, to] = drag.current < drag.anchor ? [drag.current, drag.anchor + SNAP] : [drag.anchor, drag.current];
  return { key: drag.key, from, to };
});
const clock = (minutes: number) =>
  `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;

/** Hauteur d'une heure, en pixels. */
const HOUR = 48;
const hours = Array.from({ length: 24 }, (_, h) => h);
const headFmt = new Intl.DateTimeFormat("fr-FR", { weekday: "short" });

let now = $state(new Date());
$effect(() => {
  const timer = setInterval(() => (now = new Date()), 60_000);
  return () => clearInterval(timer);
});
const todayKey = $derived(dayKey(now));
const nowMinutes = $derived(now.getHours() * 60 + now.getMinutes());

/** Journées entières et événements sur plusieurs jours : bandeau du haut. */
const banners = $derived(
  eventsByDay(
    events.filter((e) => !isTimed(e) && e.kind !== "working_location"),
    days,
  ),
);
/** Lieux de travail (« Bureau », « Domicile ») : une mention sous la date. */
const places = $derived(
  eventsByDay(
    events.filter((e) => e.kind === "working_location" && e.status !== "cancelled"),
    days,
  ),
);
const placeIcon = (title: string) => (/domicile|maison|home|télétravail/i.test(title) ? "home" : "building");
const placed = $derived(new Map(days.map((key) => [key, layoutDay(events, key)])));

let scroller: HTMLDivElement | undefined = $state();
let scrolled = false;
$effect(() => {
  // Au premier affichage, montrer la journée à partir de 7 h.
  if (scroller && !scrolled) {
    scroller.scrollTop = 7 * HOUR;
    scrolled = true;
  }
});

const px = (minutes: number) => `${(minutes / 60) * HOUR}px`;
</script>

<div class="timegrid" style:--cols={days.length} style:--hour="{HOUR}px" role="grid" aria-label={days.length === 1 ? "Vue du jour" : "Vue de la semaine"}>
  <div class="row head" role="row">
    <div class="gutter"></div>
    {#each days as key (key)}
      {@const date = parseDayKey(key)}
      <div role="columnheader">
        <button class="dayhead" class:today={key === todayKey} onclick={() => onOpenDay(key)} aria-label="Afficher le {date.toLocaleDateString('fr-FR', { dateStyle: 'full' })}">
          <span class="weekday">{headFmt.format(date)}</span>
          <span class="num">{date.getDate()}</span>
        </button>
        {#each (places.get(key) ?? []).slice(0, 1) as place (eventKey(place))}
          <button class="place" title="Lieu de travail : {place.title}" onclick={() => onSelect(place)}>
            <Icon name={placeIcon(place.title)} size={13} /><span>{place.title}</span>
          </button>
        {/each}
      </div>
    {/each}
  </div>

  <div class="row allday" role="row">
    <div class="gutter label">Journée</div>
    {#each days as key (key)}
      <div class="allday-cell" role="gridcell">
        {#each banners.get(key) ?? [] as event (eventKey(event))}
          <button class="banner" style:--cal-color={colorOf.get(event.calendar_id) ?? "var(--accent)"} onclick={() => onSelect(event)}>
            {event.title || "(Sans titre)"}
          </button>
        {/each}
      </div>
    {/each}
  </div>

  <div class="scroll" bind:this={scroller}>
    <div class="row body" role="row">
      <div class="gutter hours" aria-hidden="true">
        {#each hours as h (h)}
          <span style:top={px(h * 60)}>{h === 0 ? "" : `${String(h).padStart(2, "0")}:00`}</span>
        {/each}
      </div>
      {#each days as key (key)}
        <div
          class="column"
          class:today={key === todayKey}
          role="gridcell"
          tabindex="-1"
          data-day={key}
          onpointerdown={(e) => startDrag(e, key)}
          onpointermove={moveDrag}
          onpointerup={endDrag}
          onpointercancel={() => (drag = null)}
        >
          {#each placed.get(key) ?? [] as p (eventKey(p.event))}
            <button
              class="event"
              class:short={p.height < 40}
              class:tentative={p.event.status === "tentative"}
              style:--cal-color={colorOf.get(p.event.calendar_id) ?? "var(--accent)"}
              style:top={px(p.top)}
              style:height={px(p.height)}
              style:left="calc({p.column} * 100% / {p.columns})"
              style:width="calc(100% / {p.columns} - 3px)"
              onclick={() => onSelect(p.event)}
            >
              <span class="title">{p.event.title || "(Sans titre)"}</span>
              <span class="time">{formatRange(p.event)}</span>
            </button>
          {/each}
          {#if draftRange?.key === key}
            <div class="draft" style:top={px(draftRange.from)} style:height={px(draftRange.to - draftRange.from)} aria-hidden="true">
              {clock(draftRange.from)} – {clock(draftRange.to)}
            </div>
          {/if}
          {#if key === todayKey}
            <div class="now" style:top={px(nowMinutes)} aria-hidden="true"></div>
          {/if}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .timegrid {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    container-type: inline-size;
  }

  .row {
    display: grid;
    grid-template-columns: 56px repeat(var(--cols), minmax(0, 1fr));
  }

  /* Même gouttière de défilement partout : colonnes alignées. */
  .head,
  .allday,
  .scroll {
    scrollbar-gutter: stable;
  }

  .head {
    overflow: hidden;
    border-bottom: 1px solid var(--border);
  }

  [role="columnheader"] {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding-bottom: 4px;
  }

  .dayhead {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    width: 100%;
    padding: 8px 4px 4px;
    border-radius: 0;
  }

  .weekday {
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    color: var(--fg-dim);
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .num {
    display: inline-grid;
    place-items: center;
    min-width: 32px;
    height: 32px;
    border-radius: 999px;
    font-weight: var(--weight-semibold);
    font-size: var(--text-xl);
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
  }

  /* Lieu de travail : discret, comme dans Google Agenda. */
  .place {
    display: inline-flex;
    gap: 4px;
    max-width: 100%;
    min-height: 0;
    padding: 1px 6px;
    font-size: var(--text-2xs);
    font-weight: var(--weight-medium);
    color: var(--fg-dim);
  }

  .place span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dayhead.today .num {
    background: var(--accent-bg);
    color: var(--accent-fg);
  }

  .allday {
    border-bottom: 1px solid var(--border);
    max-height: 96px;
    overflow-y: auto;
  }

  .label {
    font-size: var(--text-2xs);
    color: var(--fg-dim);
    padding: 4px;
    text-align: right;
  }

  .allday-cell {
    display: grid;
    align-content: start;
    gap: 2px;
    padding: 2px;
    min-height: 26px;
    border-left: 1px solid var(--border);
  }

  .banner {
    display: block;
    min-height: 0;
    padding: 2px 8px;
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    border-radius: var(--radius-s);
    background: var(--event-bg-strong);
    color: var(--event-fg);
  }

  .banner:hover {
    background: color-mix(in srgb, var(--cal-color) 40%, var(--view-bg));
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .body {
    height: calc(24 * var(--hour));
  }

  .hours {
    position: relative;
  }

  .hours span {
    position: absolute;
    right: 8px;
    transform: translateY(-50%);
    font-size: var(--text-2xs);
    color: var(--fg-faint);
    font-variant-numeric: tabular-nums;
  }

  .column {
    user-select: none;
    position: relative;
    cursor: cell;
    border-left: 1px solid var(--border);
    background-image: linear-gradient(to bottom, var(--border) 1px, transparent 1px);
    background-size: 100% var(--hour);
  }

  .column:focus {
    outline: none;
  }

  .column.today {
    background-color: color-mix(in srgb, var(--today-bg) 50%, transparent);
  }

  .event {
    position: absolute;
    justify-content: flex-start;
    min-height: 0;
    display: flex;
    flex-direction: column;
    align-items: start;
    gap: 0;
    padding: 2px 6px;
    overflow: hidden;
    text-align: left;
    font-size: var(--text-xs);
    line-height: 1.3;
    border-radius: var(--radius-s);
    border-left: 3px solid var(--cal-color);
    background: var(--event-bg);
    color: var(--event-fg);
  }

  .event:hover {
    background: var(--event-bg-hover);
  }

  .event.tentative {
    background: repeating-linear-gradient(
      135deg,
      color-mix(in srgb, var(--cal-color) 18%, var(--view-bg)) 0 6px,
      var(--view-bg) 6px 12px
    );
  }

  .event .title {
    font-weight: var(--weight-semibold);
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .event .time {
    opacity: 0.8;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .event.short {
    flex-direction: row;
    gap: 6px;
    padding-block: 0;
  }

  .event.short .time {
    display: none;
  }

  .now {
    position: absolute;
    left: 0;
    right: 0;
    height: 2px;
    background: var(--now);
    pointer-events: none;
  }

  .draft {
    position: absolute;
    left: 2px;
    right: 4px;
    padding: 2px 6px;
    border-radius: var(--radius-s);
    background: color-mix(in srgb, var(--accent-bg) 22%, transparent);
    border: 1px solid var(--accent-bg);
    color: var(--accent);
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    font-variant-numeric: tabular-nums;
    pointer-events: none;
  }

  .now::before {
    content: "";
    position: absolute;
    left: -5px;
    top: -4px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--now);
  }

  /* Semaine en fenêtre étroite : on ne garde que les titres. */
  @container (max-width: 560px) {
    .row {
      grid-template-columns: 40px repeat(var(--cols), minmax(0, 1fr));
    }

    .weekday {
      display: none;
    }

    .event .time {
      display: none;
    }

    .event {
      padding: 1px 3px;
      font-size: 11px;
    }
  }
</style>
