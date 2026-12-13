<script lang="ts">
import { dayKey, eventKey, formatRange, parseDayKey, startDate } from "../dates";
import { _, locale } from "../i18n";
import type { CalEvent } from "../types";
import Icon from "./Icon.svelte";

interface Props {
  query: string;
  /** `null` : recherche en cours. */
  results: CalEvent[] | null;
  colorOf: Map<string, string>;
  onSelect: (e: CalEvent) => void;
}

const { query, results, colorOf, onSelect }: Props = $props();

const todayKey = dayKey(new Date());
const dayFmt = new Intl.DateTimeFormat(locale, { weekday: "long", day: "numeric", month: "long", year: "numeric" });

/** Groupes par jour : à venir (du plus proche au plus lointain), puis passés (du plus récent au plus ancien). */
const sections = $derived.by(() => {
  const list = (results ?? []).filter((e) => e.status !== "cancelled");
  const now = Date.now();
  const group = (events: CalEvent[]) => {
    const days = new Map<string, CalEvent[]>();
    for (const e of events) {
      const key = dayKey(startDate(e));
      days.set(key, [...(days.get(key) ?? []), e]);
    }
    return [...days];
  };
  const byStart = (a: CalEvent, b: CalEvent) => startDate(a).getTime() - startDate(b).getTime();
  return [
    {
      title: _("À venir"),
      days: group(list.filter((e) => startDate(e).getTime() >= now - 3_600_000).toSorted(byStart)),
    },
    {
      title: _("Passés"),
      days: group(list.filter((e) => startDate(e).getTime() < now - 3_600_000).toSorted((a, b) => byStart(b, a))),
    },
  ].filter((s) => s.days.length > 0);
});
</script>

<div class="results" aria-label={_("Résultats de recherche")}>
  {#if results === null}
    <p class="empty">{_("Recherche…")}</p>
  {:else if sections.length === 0}
    <p class="empty">{_("Aucun événement ne correspond à « {query} ».", { query })}</p>
  {/if}
  {#each sections as section (section.title)}
    <h2>{section.title}</h2>
    {#each section.days as [key, list] (key)}
      <section>
        <h3 class:today={key === todayKey}>{dayFmt.format(parseDayKey(key))}</h3>
        <ul>
          {#each list as event (eventKey(event))}
            <li>
              <button onclick={() => onSelect(event)} style:--cal-color={colorOf.get(event.calendar_id) ?? "var(--accent)"}>
                <span class="time">{formatRange(event)}</span>
                <span class="dot" aria-hidden="true"></span>
                <span class="text">
                  <span class="title">{event.title || _("(Sans titre)")}</span>
                  {#if event.location}<span class="where">{event.location}</span>{/if}
                </span>
                {#if event.conference}<span class="visio" title={_("Visio")}><Icon name="video" size={14} /></span>{/if}
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  {/each}
</div>

<style>
  .results {
    flex: 1;
    overflow-y: auto;
    padding: 8px 24px 28px;
    container-type: inline-size;
  }

  .empty {
    color: var(--fg-dim);
    text-align: center;
    margin-top: 64px;
  }

  h2 {
    margin: 20px 0 4px;
    font-size: var(--text-xl);
    font-weight: var(--weight-bold);
    letter-spacing: -0.015em;
  }

  h3 {
    position: sticky;
    top: -8px;
    margin: 12px 0 2px;
    padding: 6px 0;
    font-size: var(--text-s);
    font-weight: var(--weight-semibold);
    color: var(--fg-dim);
    background: var(--view-bg);
  }

  h3::first-letter {
    text-transform: uppercase;
  }

  h3.today {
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
    font-size: var(--text-s);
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
    font-weight: var(--weight-semibold);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .where {
    font-size: var(--text-xs);
    color: var(--fg-dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .visio {
    display: inline-flex;
    color: var(--fg-dim);
  }

  @container (max-width: 480px) {
    button {
      grid-template-columns: auto 1fr auto;
      grid-template-areas: "dot text visio" ". time time";
      row-gap: 2px;
    }

    .time {
      grid-area: time;
      font-size: var(--text-xs);
    }
  }
</style>
