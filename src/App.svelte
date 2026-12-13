<script lang="ts">
import { backend } from "./lib/backend";
import EventDetails from "./lib/components/EventDetails.svelte";
import HeaderBar from "./lib/components/HeaderBar.svelte";
import MonthView from "./lib/components/MonthView.svelte";
import Sidebar from "./lib/components/Sidebar.svelte";
import { addDays, monthGrid, parseDayKey } from "./lib/dates";
import type { CalEvent, Calendar } from "./lib/types";

const today = new Date();
let cursor = $state({ year: today.getFullYear(), month: today.getMonth() + 1 });
let calendars = $state<Calendar[]>([]);
let events = $state<CalEvent[]>([]);
let selected = $state<CalEvent | null>(null);
let sidebarOpen = $state(true);
let error = $state<string | null>(null);

const days = $derived(monthGrid(cursor.year, cursor.month));
const visibleIds = $derived(new Set(calendars.filter((c) => c.visible).map((c) => c.id)));
const visibleEvents = $derived(events.filter((e) => visibleIds.has(e.calendar_id)));
const colorOf = $derived(new Map(calendars.map((c) => [c.id, c.color])));

async function load() {
  const first = days[0];
  const last = days[days.length - 1];
  if (!first || !last) return;
  try {
    calendars = await backend.calendars();
    events = await backend.eventsBetween(parseDayKey(first), addDays(parseDayKey(last), 1));
    error = null;
  } catch (e) {
    error = String(e);
  }
}

$effect(() => {
  void days;
  load();
});

function shiftMonth(delta: number) {
  const d = new Date(cursor.year, cursor.month - 1 + delta, 1);
  cursor = { year: d.getFullYear(), month: d.getMonth() + 1 };
}

async function toggleCalendar(id: string, visible: boolean) {
  await backend.setCalendarVisible(id, visible);
  calendars = calendars.map((c) => (c.id === id ? { ...c, visible } : c));
}

function onKeydown(e: KeyboardEvent) {
  if (e.target instanceof HTMLInputElement) return;
  if (e.key === "Escape") selected = null;
  else if (e.key === "PageUp") shiftMonth(-1);
  else if (e.key === "PageDown") shiftMonth(1);
  else if (e.key === "t") cursor = { year: today.getFullYear(), month: today.getMonth() + 1 };
}
</script>

<svelte:window onkeydown={onKeydown} />

<div class="window" class:sidebar-open={sidebarOpen}>
  <HeaderBar
    year={cursor.year}
    month={cursor.month}
    demo={backend.demo}
    onPrevious={() => shiftMonth(-1)}
    onNext={() => shiftMonth(1)}
    onToday={() => (cursor = { year: today.getFullYear(), month: today.getMonth() + 1 })}
    onToggleSidebar={() => (sidebarOpen = !sidebarOpen)}
  />
  <div class="body">
    {#if sidebarOpen}
      <Sidebar {calendars} events={visibleEvents} {colorOf} onToggle={toggleCalendar} onSelect={(e) => (selected = e)} />
    {/if}
    <main>
      {#if error}
        <p role="alert" class="error">{error}</p>
      {/if}
      <MonthView {days} month={cursor.month} events={visibleEvents} {colorOf} onSelect={(e) => (selected = e)} />
    </main>
  </div>
  {#if selected}
    <EventDetails
      event={selected}
      calendar={calendars.find((c) => c.id === selected?.calendar_id)}
      onClose={() => (selected = null)}
      onJoin={(url) => backend.openJoinUrl(url)}
    />
  {/if}
</div>

<style>
  .window {
    display: grid;
    grid-template-rows: auto 1fr;
    height: 100%;
  }

  .body {
    display: flex;
    min-height: 0;
  }

  main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--view-bg);
  }

  .error {
    margin: 8px;
    padding: 8px 12px;
    border-radius: var(--radius);
    background: #e01b2422;
  }

  /* Fenêtre étroite : la barre latérale passe en surimpression. */
  @media (max-width: 720px) {
    .body :global(aside) {
      position: absolute;
      inset: 48px auto 0 0;
      z-index: 5;
      box-shadow: var(--shadow);
    }
  }
</style>
