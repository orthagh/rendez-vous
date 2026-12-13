<script lang="ts">
import { type DayKey, dayKey, eventKey, eventsByDay, formatStart, isAllDay, parseDayKey } from "../dates";
import { type PlaceRun, placeIcon, placeRuns } from "../places";
import type { CalEvent } from "../types";
import type { DayWeather } from "../weather";
import Icon from "./Icon.svelte";
import WeatherBadge from "./WeatherBadge.svelte";

interface Props {
  days: DayKey[];
  month: number;
  events: CalEvent[];
  colorOf: Map<string, string>;
  onSelect: (e: CalEvent) => void;
  onOpenDay: (key: DayKey) => void;
  /** Clic dans le vide d'une case : nouvel événement ce jour-là. */
  onCreate: (day: Date) => void;
  /** Prévisions météo des jours à venir. */
  weather: Map<DayKey, DayWeather>;
}

const { days, month, events, colorOf, onSelect, onOpenDay, onCreate, weather }: Props = $props();

function createOn(e: MouseEvent, key: DayKey) {
  const target = e.target as Element;
  if (target === e.currentTarget || target.tagName === "UL") onCreate(parseDayKey(key));
}

const todayKey = dayKey(new Date());
const byDay = $derived(
  eventsByDay(
    events.filter((e) => e.kind !== "working_location"),
    days,
  ),
);
/** Lieux de travail : bande fine, continue d'un jour à l'autre sur une même semaine. */
const placeOf = $derived.by(() => {
  const out = new Map<DayKey, { run: PlaceRun; first: boolean; last: boolean }>();
  for (const run of placeRuns(events, days, 7)) {
    for (let i = run.start; i < run.start + run.span; i++) {
      const key = days[i];
      if (key) out.set(key, { run, first: i === run.start, last: i === run.start + run.span - 1 });
    }
  }
  return out;
});
const weekdays = Array.from({ length: 7 }, (_, i) =>
  new Intl.DateTimeFormat("fr-FR", { weekday: "short" }).format(new Date(2026, 10, 30 + i)),
);
const MAX_VISIBLE = 3;
</script>

<div class="month" role="grid" aria-label="Vue mensuelle">
  <div class="weekdays" role="row">
    {#each weekdays as name (name)}
      <div role="columnheader">{name}</div>
    {/each}
  </div>
  <div class="cells">
    {#each days as key (key)}
      {@const date = parseDayKey(key)}
      {@const list = byDay.get(key) ?? []}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div
        class="cell"
        role="gridcell"
        class:other-month={date.getMonth() + 1 !== month}
        class:today={key === todayKey}
        class:weekend={date.getDay() === 0 || date.getDay() === 6}
        data-day={key}
        tabindex="-1"
        onclick={(e) => createOn(e, key)}
      >
        <button class="day-number" aria-label="Afficher le {date.toLocaleDateString('fr-FR', { dateStyle: 'full' })}" onclick={() => onOpenDay(key)}>{date.getDate()}</button>
        <span class="wx-slot"><WeatherBadge weather={weather.get(key)} size={13} /></span>
        {#if placeOf.get(key)}
          {@const p = placeOf.get(key)}
          {#if p}
            <button
              class="place"
              class:first={p.first}
              class:last={p.last}
              title="Lieu de travail : {p.run.title}"
              onclick={() => onSelect(p.run.event)}
            >
              {#if p.first}<Icon name={placeIcon(p.run.title)} size={12} /><span>{p.run.title}</span>{/if}
            </button>
          {/if}
        {/if}
        <ul>
          {#each list.slice(0, MAX_VISIBLE) as event (eventKey(event))}
            <li>
              <button
                class="event"
                class:all-day={isAllDay(event)}
                style:--cal-color={colorOf.get(event.calendar_id) ?? "var(--accent)"}
                onclick={() => onSelect(event)}
              >
                <span class="dot" aria-hidden="true"></span>
                {#if !isAllDay(event)}<span class="time">{formatStart(event)}</span>{/if}
                {#if event.conference}<span class="cam" title="Visio"><Icon name="video" size={12} /></span>{/if}
                <span class="title">{event.title}</span>
              </button>
            </li>
          {/each}
        </ul>
        {#if list.length > MAX_VISIBLE}
          <button class="more" onclick={() => onOpenDay(key)}>+{list.length - MAX_VISIBLE} autres</button>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .month {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    container-type: inline-size;
  }

  .weekdays,
  .cells {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
  }

  .weekdays div {
    padding: 8px 10px 6px;
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    color: var(--fg-dim);
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .cells {
    flex: 1;
    grid-template-rows: repeat(6, minmax(0, 1fr));
  }

  .cell {
    position: relative;
    cursor: cell;
    border-top: 1px solid var(--border);
    border-left: 1px solid var(--border);
    padding: 4px;
    min-height: 0;
    /* Laisse dépasser d'un pixel (la bordure) les bandes de lieu. */
    overflow: clip;
    overflow-clip-margin: 1px;
  }

  .cell:nth-child(7n + 1) {
    border-left: none;
  }

  .other-month {
    color: var(--fg-faint);
    background: color-mix(in srgb, var(--window-bg) 60%, transparent);
  }

  .today {
    background: color-mix(in srgb, var(--today-bg) 60%, transparent);
  }

  .weekend {
    background-color: var(--weekend-bg);
  }

  .wx-slot {
    position: absolute;
    top: 6px;
    right: 6px;
    pointer-events: none;
  }

  /* Bande de lieu : déborde sur la bordure et les marges des cases voisines
   * pour former une ligne continue sur la semaine. */
  .place {
    display: flex;
    justify-content: flex-start;
    gap: 4px;
    width: calc(100% + 9px);
    min-height: 18px;
    margin: 2px 0 2px -5px;
    padding: 0 6px;
    font-size: var(--text-2xs);
    font-weight: var(--weight-medium);
    color: var(--fg-dim);
    border-radius: 0;
    background: var(--hover);
  }

  .place.first {
    width: calc(100% + 4px);
    margin-left: 0;
    border-top-left-radius: 999px;
    border-bottom-left-radius: 999px;
  }

  .place.last {
    width: calc(100% + 5px);
    border-top-right-radius: 999px;
    border-bottom-right-radius: 999px;
  }

  .place.first.last {
    width: 100%;
  }

  .place:hover {
    background: var(--active);
  }

  .cam {
    display: inline-flex;
    flex: none;
    color: var(--fg-dim);
  }

  .place span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .today .day-number {
    background: var(--accent-bg);
    color: var(--accent-fg);
  }

  .day-number {
    min-height: 0;
    display: inline-grid;
    place-items: center;
    min-width: 24px;
    height: 24px;
    padding: 0 4px;
    border-radius: 999px;
    font-weight: var(--weight-semibold);
    font-size: var(--text-s);
    font-variant-numeric: tabular-nums;
  }

  ul {
    list-style: none;
    margin: 2px 0 0;
    padding: 0;
    display: grid;
    gap: 2px;
  }

  .event {
    display: flex;
    justify-content: flex-start;
    min-height: 0;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 2px 6px;
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    border-radius: var(--radius-s);
  }

  .event.all-day {
    background: var(--event-bg-strong);
    color: var(--event-fg);
    font-weight: var(--weight-semibold);
  }

  .event.all-day .dot {
    display: none;
  }

  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--cal-color);
  }

  .time {
    color: var(--fg-dim);
    font-weight: var(--weight-regular);
    font-variant-numeric: tabular-nums;
  }

  .title {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .more {
    min-height: 0;
    font-size: var(--text-2xs);
    color: var(--fg-dim);
    padding: 0 6px;
  }

  /* Étroit : on ne garde que des pastilles, comme GNOME Calendar en mobile. */
  @container (max-width: 560px) {
    .wx-slot {
      display: none;
    }

    .event .time,
    .event .title,
    .place span,
    .cam,
    .more {
      display: none;
    }

    ul {
      display: flex;
      flex-wrap: wrap;
    }

    .event {
      width: auto;
      padding: 2px;
    }

    .event.all-day {
      width: 100%;
      height: 6px;
      padding: 0;
    }
  }
</style>
