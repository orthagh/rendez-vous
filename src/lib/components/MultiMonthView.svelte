<script lang="ts">
import { type DayKey, dayKey, eventKey, eventsByDay, isAllDay, monthGrid, parseDayKey, startDate } from "../dates";
import { _, locale, ngettext } from "../i18n";
import type { CalEvent } from "../types";
import Icon from "./Icon.svelte";

interface Props {
  /** Mois affichés (3 pour un trimestre, 12 pour une année). */
  months: { year: number; month: number }[];
  events: CalEvent[];
  colorOf: Map<string, string>;
  /** Année : mini-mois avec pastilles ; trimestre : titres des événements. */
  dense: boolean;
  onSelect: (e: CalEvent) => void;
  onOpenDay: (key: DayKey) => void;
  onOpenMonth: (day: Date) => void;
  onCreate: (day: Date) => void;
}

const { months, events, colorOf, dense, onSelect, onOpenDay, onOpenMonth, onCreate }: Props = $props();

const MAX_TITLES = 3;
const MAX_DOTS = 3;
// Initiales des jours, du lundi (30 novembre 2026) au dimanche.
const initials = Array.from({ length: 7 }, (_, i) =>
  new Intl.DateTimeFormat(locale, { weekday: "narrow" }).format(new Date(2026, 10, 30 + i)),
);
const monthFmt = new Intl.DateTimeFormat(locale, { month: "long" });
const monthYearFmt = new Intl.DateTimeFormat(locale, { month: "long", year: "numeric" });
const timeFmt = new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit" });
const todayKey = dayKey(new Date());

const grids = $derived(
  months.map((m) => ({
    ...m,
    days: monthGrid(m.year, m.month),
    name: monthFmt.format(new Date(m.year, m.month - 1, 1)),
    label: monthYearFmt.format(new Date(m.year, m.month - 1, 1)),
  })),
);
const shown = $derived(events.filter((e) => e.status !== "cancelled" && e.kind !== "working_location"));
const byDay = $derived(eventsByDay(shown, [...new Set(grids.flatMap((g) => g.days))]));

/** Couleurs distinctes des agendas occupés ce jour-là. */
function dots(list: CalEvent[]): string[] {
  return [...new Set(list.map((e) => colorOf.get(e.calendar_id) ?? "var(--accent)"))].slice(0, MAX_DOTS);
}

function createOn(e: MouseEvent, key: DayKey) {
  if (e.target === e.currentTarget) onCreate(parseDayKey(key));
}
</script>

<div class="months" class:dense aria-label={dense ? _("Vue de l'année") : _("Vue du trimestre")}>
  {#each grids as g (`${g.year}-${g.month}`)}
    <section class="month">
      <h2>
        <button onclick={() => onOpenMonth(new Date(g.year, g.month - 1, 1))} title={_("Afficher le mois")}>{g.name}</button>
      </h2>
      <div class="grid" role="grid" aria-label={g.label}>
        {#each initials as initial, i (i)}
          <span class="initial" aria-hidden="true">{initial}</span>
        {/each}
        {#each g.days as key (key)}
          {@const date = parseDayKey(key)}
          {@const list = byDay.get(key) ?? []}
          {@const other = date.getMonth() + 1 !== g.month}
          {#if dense}
            <button
              class="mini-day"
              class:other
              class:today={key === todayKey}
              class:weekend={date.getDay() === 0 || date.getDay() === 6}
              aria-label={list.length
                ? ngettext("{date}, {n} événement", "{date}, {n} événements", list.length, {
                    date: date.toLocaleDateString(locale, { dateStyle: "full" }),
                  })
                : date.toLocaleDateString(locale, { dateStyle: "full" })}
              onclick={() => onOpenDay(key)}
            >
              <span class="n">{date.getDate()}</span>
              {#if !other && list.length > 0}
                <span class="dots" aria-hidden="true">
                  {#each dots(list) as color (color)}<span style:background={color}></span>{/each}
                </span>
              {/if}
            </button>
          {:else}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <div
              class="cell"
              class:other
              class:today={key === todayKey}
              class:weekend={date.getDay() === 0 || date.getDay() === 6}
              role="gridcell"
              tabindex="-1"
              onclick={(e) => createOn(e, key)}
            >
              <button class="n" onclick={() => onOpenDay(key)} aria-label={_("Afficher le {date}", { date: date.toLocaleDateString(locale, { dateStyle: "full" }) })}>
                {date.getDate()}
              </button>
              {#if !other}
                {#each list.slice(0, MAX_TITLES) as event (eventKey(event))}
                  <button
                    class="event"
                    class:all-day={isAllDay(event)}
                    style:--cal-color={colorOf.get(event.calendar_id) ?? "var(--accent)"}
                    title="{isAllDay(event) ? '' : `${timeFmt.format(startDate(event))} `}{event.title}"
                    onclick={() => onSelect(event)}
                  >
                    {#if event.conference}<span class="cam"><Icon name="video" size={11} /></span>{/if}{event.title || _("(Sans titre)")}
                  </button>
                {/each}
                {#if list.length > MAX_TITLES}
                  <button class="more" onclick={() => onOpenDay(key)}>+{list.length - MAX_TITLES}</button>
                {/if}
              {/if}
            </div>
          {/if}
        {/each}
      </div>
    </section>
  {/each}
</div>

<style>
  .months {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 0 20px;
    padding: 8px 20px 20px;
  }

  .months.dense {
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 12px 28px;
    align-content: start;
    padding: 12px 28px 28px;
  }

  /* Grand écran : les 12 mois occupent toute la place (4 × 3), les jours
   * grandissent avec la fenêtre. */
  @media (min-width: 1100px) and (min-height: 640px) {
    .months.dense {
      grid-template-columns: repeat(4, minmax(0, 1fr));
      grid-template-rows: repeat(3, minmax(0, 1fr));
      align-content: stretch;
      gap: 1.5vh 3vw;
      padding: 1.5vh 3vw 2.5vh;
      overflow: hidden;
    }

    .dense .mini-day {
      min-height: 0;
      font-size: clamp(var(--text-xs), 0.55vw + 0.45vh, var(--text-l));
    }

    .dense .mini-day.today .n {
      width: 1.9em;
      height: 1.9em;
    }

    .dense h2 button {
      font-size: clamp(var(--text-m), 0.6vw + 0.5vh, var(--text-xl));
      padding-block: 0.3vh;
    }

    .dense .initial {
      font-size: clamp(var(--text-2xs), 0.4vw + 0.35vh, var(--text-s));
    }

    .dense .dots span {
      width: 5px;
      height: 5px;
    }
  }

  .month {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  h2 {
    margin: 0;
    font-size: inherit;
  }

  h2 button {
    padding: 6px 4px;
    font-size: var(--text-l);
    font-weight: var(--weight-bold);
    letter-spacing: -0.01em;
    text-transform: capitalize;
  }

  .dense h2 button {
    font-size: var(--text-m);
    color: var(--accent);
  }

  .grid {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    grid-template-rows: auto repeat(6, minmax(0, 1fr));
  }

  .initial {
    padding: 4px 0;
    font-size: var(--text-2xs);
    font-weight: var(--weight-semibold);
    color: var(--fg-faint);
    text-align: center;
  }

  /* Année : jours compacts, pastilles de couleur des agendas occupés. */
  .mini-day {
    position: relative;
    display: grid;
    place-items: center;
    min-height: 30px;
    padding: 0;
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
    border-radius: 999px;
  }

  .mini-day.weekend {
    color: var(--fg-dim);
    background: var(--weekend-bg);
    border-radius: 0;
  }

  .mini-day.other {
    visibility: hidden;
  }

  .mini-day.today .n {
    display: inline-grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 999px;
    background: var(--accent-bg);
    color: var(--accent-fg);
    font-weight: var(--weight-bold);
  }

  .dots {
    position: absolute;
    bottom: 1px;
    display: flex;
    gap: 2px;
  }

  .dots span {
    width: 4px;
    height: 4px;
    border-radius: 50%;
  }

  /* Trimestre : cases avec les premiers titres du jour. */
  .cell {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    min-height: 92px;
    padding: 2px 3px 4px;
    border-top: 1px solid var(--border);
    cursor: cell;
  }

  .cell.weekend {
    background: var(--weekend-bg);
  }

  .cam {
    display: inline-flex;
    vertical-align: -1px;
    margin-right: 3px;
  }

  /* Jours des mois voisins : déjà affichés dans leur propre mois. */
  .cell.other {
    visibility: hidden;
  }

  .cell .n {
    align-self: flex-start;
    min-width: 24px;
    min-height: 24px;
    padding: 0 4px;
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    font-variant-numeric: tabular-nums;
    border-radius: 999px;
  }

  .cell.today .n {
    background: var(--accent-bg);
    color: var(--accent-fg);
  }

  .event,
  .more {
    display: block;
    min-height: 0;
    padding: 1px 5px;
    font-size: var(--text-2xs);
    font-weight: var(--weight-medium);
    line-height: 1.35;
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    border-radius: 4px;
  }

  .event {
    border-left: 2px solid var(--cal-color);
    border-radius: 2px 4px 4px 2px;
    background: var(--event-bg);
    color: var(--event-fg);
  }

  .event.all-day {
    border-left: none;
    border-radius: 4px;
    background: var(--event-bg-strong);
  }

  .more {
    color: var(--fg-dim);
  }

  @media (max-width: 900px) {
    .months:not(.dense) {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
