<script lang="ts">
import { formatStart, isAllDay } from "../dates";
import type { CalEvent, Calendar } from "../types";

interface Props {
  calendars: Calendar[];
  events: CalEvent[];
  colorOf: Map<string, string>;
  onToggle: (id: string, visible: boolean) => void;
  onSelect: (e: CalEvent) => void;
}

const { calendars, events, colorOf, onToggle, onSelect }: Props = $props();

const dayFmt = new Intl.DateTimeFormat("fr-FR", { weekday: "long", day: "numeric", month: "long" });

/** Les 7 prochains jours, comme la liste « À venir » de GNOME Calendar. */
const upcoming = $derived.by(() => {
  const now = Date.now();
  const horizon = now + 7 * 24 * 3600 * 1000;
  return events
    .filter((e) => e.status !== "cancelled")
    .map((e) => ({ e, start: new Date(e.start.kind === "all_day" ? `${e.start.date}T00:00` : e.start.instant) }))
    .filter(({ start }) => start.getTime() >= now - 3600 * 1000 && start.getTime() < horizon)
    .sort((a, b) => a.start.getTime() - b.start.getTime())
    .slice(0, 8);
});
</script>

<aside>
  <section>
    <h2>À venir</h2>
    {#if upcoming.length === 0}
      <p class="empty">Rien dans les 7 prochains jours.</p>
    {:else}
      <ul class="agenda">
        {#each upcoming as { e, start } (e.id)}
          <li>
            <button onclick={() => onSelect(e)} style:--cal-color={colorOf.get(e.calendar_id) ?? "var(--accent)"}>
              <span class="bar" aria-hidden="true"></span>
              <span class="text">
                <span class="title">{e.title}</span>
                <span class="when">{dayFmt.format(start)}{isAllDay(e) ? "" : ` · ${formatStart(e)}`}</span>
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section>
    <h2>Agendas</h2>
    <ul class="calendars">
      {#each calendars as cal (cal.id)}
        <li>
          <label style:--cal-color={cal.color}>
            <input type="checkbox" checked={cal.visible} onchange={(ev) => onToggle(cal.id, ev.currentTarget.checked)} />
            <span class="swatch" aria-hidden="true"></span>
            {cal.name}
          </label>
        </li>
      {/each}
    </ul>
  </section>
</aside>

<style>
  aside {
    width: 260px;
    flex: none;
    overflow-y: auto;
    padding: 8px;
    background: var(--sidebar-bg);
    border-right: 1px solid var(--border);
  }

  h2 {
    margin: 12px 8px 6px;
    font-size: 12px;
    font-weight: 700;
    color: var(--fg-dim);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .empty {
    margin: 4px 8px;
    color: var(--fg-dim);
  }

  .agenda button {
    display: flex;
    gap: 8px;
    width: 100%;
    text-align: left;
    padding: 6px 8px;
  }

  .bar {
    flex: none;
    width: 4px;
    border-radius: 2px;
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

  .when {
    font-size: 12px;
    color: var(--fg-dim);
  }

  .when::first-letter {
    text-transform: uppercase;
  }

  label {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-radius: 6px;
    cursor: pointer;
  }

  label:hover {
    background: var(--hover);
  }

  input {
    accent-color: var(--cal-color);
    margin: 0;
  }

  .swatch {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--cal-color);
  }
</style>
