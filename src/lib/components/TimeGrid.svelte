<script lang="ts">
import { type DayKey, dayKey, eventKey, eventsByDay, formatRange, isTimed, layoutDay, parseDayKey } from "../dates";
import type { CalEvent } from "../types";

interface Props {
  days: DayKey[];
  events: CalEvent[];
  colorOf: Map<string, string>;
  onSelect: (e: CalEvent) => void;
  onOpenDay: (key: DayKey) => void;
  /** Clic dans une plage libre : nouvel événement à cette heure. */
  onCreate: (start: Date) => void;
}

const { days, events, colorOf, onSelect, onOpenDay, onCreate }: Props = $props();

function createAt(e: MouseEvent, key: DayKey) {
  if (e.target !== e.currentTarget) return;
  const halfHours = Math.floor((e.offsetY / HOUR) * 2);
  const start = parseDayKey(key);
  start.setMinutes(Math.min(halfHours, 47) * 30);
  onCreate(start);
}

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
    events.filter((e) => !isTimed(e)),
    days,
  ),
);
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
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <div class="column" class:today={key === todayKey} role="gridcell" tabindex="-1" data-day={key} onclick={(e) => createAt(e, key)}>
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

  .dayhead {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 6px;
    width: 100%;
    padding: 6px 4px;
    border-radius: 0;
  }

  .weekday {
    font-size: 12px;
    font-weight: 600;
    color: var(--fg-dim);
    text-transform: uppercase;
  }

  .num {
    display: inline-grid;
    place-items: center;
    min-width: 26px;
    height: 26px;
    border-radius: 999px;
    font-weight: 700;
    font-size: 15px;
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
    font-size: 11px;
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
    padding: 2px 6px;
    font-size: 12px;
    font-weight: 600;
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    background: var(--cal-color);
    color: #fff;
  }

  .banner:hover {
    background: color-mix(in srgb, var(--cal-color) 85%, black);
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
    right: 6px;
    transform: translateY(-50%);
    font-size: 11px;
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }

  .column {
    position: relative;
    cursor: cell;
    border-left: 1px solid var(--border);
    background-image: linear-gradient(to bottom, var(--border) 1px, transparent 1px);
    background-size: 100% var(--hour);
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
    font-size: 12px;
    line-height: 1.3;
    border-radius: 6px;
    border-left: 3px solid var(--cal-color);
    background: color-mix(in srgb, var(--cal-color) 24%, var(--view-bg));
  }

  .event:hover {
    background: color-mix(in srgb, var(--cal-color) 36%, var(--view-bg));
  }

  .event.tentative {
    background: repeating-linear-gradient(
      135deg,
      color-mix(in srgb, var(--cal-color) 18%, var(--view-bg)) 0 6px,
      var(--view-bg) 6px 12px
    );
  }

  .event .title {
    font-weight: 600;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .event .time {
    color: var(--fg-dim);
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
    background: #e01b24;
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
    background: #e01b24;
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
