<script lang="ts">
import { type DayKey, dayKey, eventKey, eventsByDay, formatStart, isAllDay, parseDayKey } from "../dates";
import type { CalEvent } from "../types";
import Icon from "./Icon.svelte";

interface Props {
  days: DayKey[];
  month: number;
  events: CalEvent[];
  colorOf: Map<string, string>;
  onSelect: (e: CalEvent) => void;
  onOpenDay: (key: DayKey) => void;
  /** Clic dans le vide d'une case : nouvel événement ce jour-là. */
  onCreate: (day: Date) => void;
}

const { days, month, events, colorOf, onSelect, onOpenDay, onCreate }: Props = $props();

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
/** Lieux de travail : mention discrète à côté du numéro du jour. */
const places = $derived(
  eventsByDay(
    events.filter((e) => e.kind === "working_location" && e.status !== "cancelled"),
    days,
  ),
);
const placeIcon = (title: string) => (/domicile|maison|home|télétravail/i.test(title) ? "home" : "building");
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
        data-day={key}
        tabindex="-1"
        onclick={(e) => createOn(e, key)}
      >
        <div class="head">
          <button class="day-number" aria-label="Afficher le {date.toLocaleDateString('fr-FR', { dateStyle: 'full' })}" onclick={() => onOpenDay(key)}>{date.getDate()}</button>
          {#each (places.get(key) ?? []).slice(0, 1) as place (eventKey(place))}
            <button class="place" title="Lieu de travail : {place.title}" onclick={() => onSelect(place)}>
              <Icon name={placeIcon(place.title)} size={12} /><span>{place.title}</span>
            </button>
          {/each}
        </div>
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
    cursor: cell;
    border-top: 1px solid var(--border);
    border-left: 1px solid var(--border);
    padding: 4px;
    min-height: 0;
    overflow: hidden;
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

  .head {
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
  }

  .place {
    display: inline-flex;
    gap: 3px;
    min-width: 0;
    min-height: 0;
    padding: 0 4px;
    font-size: var(--text-2xs);
    font-weight: var(--weight-medium);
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
    .event .time,
    .event .title,
    .place span,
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
