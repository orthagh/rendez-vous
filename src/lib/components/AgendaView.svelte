<script lang="ts">
import { type DayKey, dayKey, eventKey, eventsByDay, formatRange, parseDayKey } from "../dates";
import type { CalEvent } from "../types";

interface Props {
  days: DayKey[];
  events: CalEvent[];
  colorOf: Map<string, string>;
  onSelect: (e: CalEvent) => void;
}

const { days, events, colorOf, onSelect }: Props = $props();

const todayKey = dayKey(new Date());
const dayFmt = new Intl.DateTimeFormat("fr-FR", { weekday: "long", day: "numeric", month: "long" });
const groups = $derived([...eventsByDay(events, days)].filter(([, list]) => list.length > 0));
</script>

<div class="agenda" aria-label="Agenda">
  {#if groups.length === 0}
    <p class="empty">Aucun événement sur cette période.</p>
  {/if}
  {#each groups as [key, list] (key)}
    <section>
      <h2 class:today={key === todayKey}>
        {key === todayKey ? "Aujourd'hui · " : ""}{dayFmt.format(parseDayKey(key))}
      </h2>
      <ul>
        {#each list as event (eventKey(event))}
          <li>
            <button onclick={() => onSelect(event)} style:--cal-color={colorOf.get(event.calendar_id) ?? "var(--accent)"}>
              <span class="time">{formatRange(event)}</span>
              <span class="dot" aria-hidden="true"></span>
              <span class="text">
                <span class="title">{event.title || "(Sans titre)"}</span>
                {#if event.location}<span class="where">{event.location}</span>{/if}
              </span>
              {#if event.conference}<span class="visio" title="Visio">Visio</span>{/if}
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</div>

<style>
  .agenda {
    flex: 1;
    overflow-y: auto;
    padding: 8px 16px 24px;
    container-type: inline-size;
  }

  .empty {
    color: var(--fg-dim);
    text-align: center;
    margin-top: 48px;
  }

  h2 {
    position: sticky;
    top: -8px;
    margin: 16px 0 4px;
    padding: 6px 0;
    font-size: 13px;
    font-weight: 700;
    background: var(--view-bg);
  }

  h2::first-letter {
    text-transform: uppercase;
  }

  h2.today {
    color: var(--accent);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  button {
    display: grid;
    grid-template-columns: 130px auto 1fr auto;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 8px;
    text-align: left;
  }

  .time {
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }

  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--cal-color);
  }

  .text {
    display: grid;
    min-width: 0;
  }

  .title {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .where {
    font-size: 12px;
    color: var(--fg-dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .visio {
    font-size: 12px;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--today-bg);
    color: var(--accent);
  }

  @container (max-width: 480px) {
    button {
      grid-template-columns: auto 1fr auto;
      grid-template-areas: "dot text visio" ". time time";
      row-gap: 2px;
    }

    .time {
      grid-area: time;
      font-size: 12px;
    }
  }
</style>
