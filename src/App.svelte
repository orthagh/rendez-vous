<script lang="ts">
import { onMount } from "svelte";
import { backend } from "./lib/backend";
import AgendaView from "./lib/components/AgendaView.svelte";
import EventDetails from "./lib/components/EventDetails.svelte";
import HeaderBar from "./lib/components/HeaderBar.svelte";
import MonthView from "./lib/components/MonthView.svelte";
import Sidebar from "./lib/components/Sidebar.svelte";
import TimeGrid from "./lib/components/TimeGrid.svelte";
import Welcome from "./lib/components/Welcome.svelte";
import {
  addDays,
  type DayKey,
  dayKey,
  eventDays,
  parseDayKey,
  shiftFocus,
  type ViewKind,
  viewDays,
  viewTitle,
} from "./lib/dates";
import type { Account, CalEvent, Calendar, GoogleSetup, SyncStatus } from "./lib/types";

const VIEW_KEY = "rendez-vous.view";
const savedView = localStorage.getItem(VIEW_KEY);

let view = $state<ViewKind>(
  savedView === "day" || savedView === "week" || savedView === "agenda" ? savedView : "month",
);
let focus = $state(new Date());
let accounts = $state<Account[]>([]);
let calendars = $state<Calendar[]>([]);
let events = $state<CalEvent[]>([]);
let upcoming = $state<CalEvent[]>([]);
let selected = $state<CalEvent | null>(null);
let sync = $state<SyncStatus | null>(null);
let setup = $state<GoogleSetup | null>(null);
let loginPending = $state(false);
let loaded = $state(false);
let sidebarOpen = $state(window.innerWidth > 720);
let error = $state<string | null>(null);

const days = $derived(viewDays(view, focus));
const visibleIds = $derived(new Set(calendars.filter((c) => c.visible).map((c) => c.id)));
const visibleEvents = $derived(events.filter((e) => visibleIds.has(e.calendar_id)));
const colorOf = $derived(new Map(calendars.map((c) => [c.id, c.color])));
const busyDays = $derived(new Set<DayKey>(visibleEvents.flatMap((e) => eventDays(e))));

async function loadAccounts() {
  [accounts, setup] = await Promise.all([backend.accounts(), backend.googleSetup()]);
}

/** Relit le cache local pour la période affichée et les 7 jours à venir. */
async function load() {
  const first = days[0];
  const last = days[days.length - 1];
  if (!first || !last) return;
  const today = parseDayKey(dayKey(new Date()));
  try {
    const [cals, evs, soon] = await Promise.all([
      backend.calendars(),
      backend.eventsBetween(parseDayKey(first), addDays(parseDayKey(last), 1)),
      backend.eventsBetween(new Date(Date.now() - 3600 * 1000), addDays(today, 8)),
    ]);
    calendars = cals;
    events = evs;
    upcoming = soon.filter((e) => cals.some((c) => c.id === e.calendar_id && c.visible));
    error = null;
  } catch (e) {
    error = String(e);
  } finally {
    loaded = true;
  }
}

$effect(() => {
  void days;
  load();
});

$effect(() => {
  localStorage.setItem(VIEW_KEY, view);
});

onMount(() => {
  loadAccounts().catch((e) => (error = String(e)));
  backend.syncStatus().then((s) => (sync = s));
  const unlisten = [
    backend.onSyncStatus((s) => {
      sync = s;
      loadAccounts();
    }),
    backend.onDataChanged(() => {
      load();
      loadAccounts();
    }),
  ];
  // Retour au premier plan : resynchroniser si la dernière date de plus d'une minute.
  const onFocus = () => {
    const last = sync?.last_success ? Date.parse(sync.last_success) : 0;
    if (accounts.length > 0 && Date.now() - last > 60_000) syncNow();
  };
  window.addEventListener("focus", onFocus);
  return () => {
    window.removeEventListener("focus", onFocus);
    for (const p of unlisten) p.then((stop) => stop());
  };
});

async function syncNow() {
  try {
    sync = await backend.syncNow();
  } catch (e) {
    error = String(e);
  }
}

async function addAccount() {
  loginPending = true;
  error = null;
  try {
    await backend.addGoogleAccount();
    await loadAccounts();
  } catch (e) {
    const message = String(e);
    if (!message.includes("annulée")) error = message;
  } finally {
    loginPending = false;
  }
}

async function removeAccount(id: string) {
  try {
    await backend.removeAccount(id);
    await loadAccounts();
    await load();
  } catch (e) {
    error = String(e);
  }
}

async function toggleCalendar(id: string, visible: boolean) {
  await backend.setCalendarVisible(id, visible);
  calendars = calendars.map((c) => (c.id === id ? { ...c, visible } : c));
}

function openDay(key: DayKey) {
  focus = parseDayKey(key);
  view = "day";
}

function pick(day: Date) {
  focus = day;
  if (window.innerWidth <= 720) sidebarOpen = false;
}

const VIEW_KEYS: Record<string, ViewKind> = { j: "day", s: "week", m: "month", a: "agenda" };

function onKeydown(e: KeyboardEvent) {
  if (e.target instanceof HTMLInputElement || e.ctrlKey || e.metaKey || e.altKey) return;
  if (selected) return;
  const key = e.key.toLowerCase();
  if (e.key === "PageUp") focus = shiftFocus(view, focus, -1);
  else if (e.key === "PageDown") focus = shiftFocus(view, focus, 1);
  else if (key === "t") focus = new Date();
  else if (key in VIEW_KEYS) view = VIEW_KEYS[key] ?? view;
}

const showWelcome = $derived(loaded && !backend.demo && accounts.length === 0);
</script>

<svelte:window onkeydown={onKeydown} />

<div class="window">
  <HeaderBar
    title={viewTitle(view, focus)}
    {view}
    demo={backend.demo}
    {sync}
    onPrevious={() => (focus = shiftFocus(view, focus, -1))}
    onNext={() => (focus = shiftFocus(view, focus, 1))}
    onToday={() => (focus = new Date())}
    onView={(v) => (view = v)}
    onSync={syncNow}
    onToggleSidebar={() => (sidebarOpen = !sidebarOpen)}
  />
  <div class="body">
    {#if sidebarOpen}
      <Sidebar
        {accounts}
        {calendars}
        {upcoming}
        {colorOf}
        {focus}
        visibleDays={new Set(days)}
        {busyDays}
        {setup}
        {loginPending}
        onToggle={toggleCalendar}
        onSelect={(e) => (selected = e)}
        onPick={pick}
        onAddAccount={addAccount}
        onCancelLogin={() => backend.cancelLogin()}
        onRemoveAccount={removeAccount}
      />
    {/if}
    <main>
      {#if error}
        <p role="alert" class="error">
          {error}
          <button aria-label="Masquer l'erreur" onclick={() => (error = null)}>✕</button>
        </p>
      {/if}
      {#if showWelcome}
        <Welcome
          {setup}
          {loginPending}
          onAddAccount={addAccount}
          onCancelLogin={() => backend.cancelLogin()}
          onOpenConfigDir={() => backend.openConfigDir()}
        />
      {:else if view === "month"}
        <MonthView {days} month={focus.getMonth() + 1} events={visibleEvents} {colorOf} onSelect={(e) => (selected = e)} onOpenDay={openDay} />
      {:else if view === "agenda"}
        <AgendaView {days} events={visibleEvents} {colorOf} onSelect={(e) => (selected = e)} />
      {:else}
        <TimeGrid {days} events={visibleEvents} {colorOf} onSelect={(e) => (selected = e)} onOpenDay={openDay} />
      {/if}
    </main>
  </div>
  {#if selected}
    <EventDetails
      event={selected}
      calendar={calendars.find((c) => c.id === selected?.calendar_id)}
      onClose={() => (selected = null)}
      onOpen={(url) => backend.openExternal(url).catch((e) => (error = String(e)))}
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
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 8px;
    padding: 4px 4px 4px 12px;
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
