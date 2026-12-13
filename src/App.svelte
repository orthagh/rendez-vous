<script lang="ts">
import { onMount } from "svelte";
import { backend } from "./lib/backend";
import EventDetails from "./lib/components/EventDetails.svelte";
import EventEditor from "./lib/components/EventEditor.svelte";
import HeaderBar from "./lib/components/HeaderBar.svelte";
import Icon from "./lib/components/Icon.svelte";
import MonthView from "./lib/components/MonthView.svelte";
import MultiMonthView from "./lib/components/MultiMonthView.svelte";
import Preferences from "./lib/components/Preferences.svelte";
import SearchResults from "./lib/components/SearchResults.svelte";
import Sidebar from "./lib/components/Sidebar.svelte";
import TimeGrid from "./lib/components/TimeGrid.svelte";
import UpdateBanner from "./lib/components/UpdateBanner.svelte";
import Welcome from "./lib/components/Welcome.svelte";
import {
  addDays,
  type DayKey,
  dayKey,
  eventDays,
  monthGrid,
  parseDayKey,
  shiftFocus,
  VIEW_KINDS,
  type ViewKind,
  viewDays,
  viewMonths,
  viewTitle,
} from "./lib/dates";
import { keepDayIcon } from "./lib/dayIcon";
import { type EventForm, formFromEvent, formToInput, newForm, nextHalfHour } from "./lib/editor";
import { _, lang, locale, ngettext, pgettext } from "./lib/i18n";
import { descriptionHtml } from "./lib/sanitize";
import type { Account, CalEvent, Calendar, GoogleSetup, SyncStatus } from "./lib/types";
import {
  type DayWeather,
  demoForecast,
  demoPlaces,
  forecast,
  inUnit,
  type PlaceSuggestion,
  savedPlace,
  savedUnit,
  savePlace,
  saveUnit,
  searchPlaces,
  type TempUnit,
  type WeatherPlace,
} from "./lib/weather";

const VIEW_KEY = "rendez-vous.view";
const savedView = localStorage.getItem(VIEW_KEY);

let view = $state<ViewKind>(VIEW_KINDS.find((v) => v === savedView) ?? "month");
let focus = $state(new Date());
let accounts = $state<Account[]>([]);
let calendars = $state<Calendar[]>([]);
let events = $state<CalEvent[]>([]);
let upcoming = $state<CalEvent[]>([]);
let selected = $state<CalEvent | null>(null);
/** Éditeur ouvert : création, ou modification de `event`. */
let editing = $state<{ form: EventForm; event: CalEvent | null } | null>(null);
const LAST_CALENDAR_KEY = "rendez-vous.last-calendar";
let sync = $state<SyncStatus | null>(null);
let setup = $state<GoogleSetup | null>(null);
let loginPending = $state(false);
// Rouvertes après un changement de langue (l'interface vient d'être rechargée).
let preferencesOpen = $state(sessionStorage.getItem("rendez-vous.reopen-preferences") === "1");
sessionStorage.removeItem("rendez-vous.reopen-preferences");
let loaded = $state(false);
/** En dessous, la barre latérale passe en surimpression et se masque seule. */
const NARROW = "(max-width: 800px)";
let narrow = $state(window.matchMedia(NARROW).matches);
let sidebarOpen = $state(!window.matchMedia(NARROW).matches);
let error = $state<string | null>(null);
/** Recherche : texte saisi et résultats (`null` pendant la requête). */
let query = $state("");
let found = $state<CalEvent[] | null>(null);
/** Incrémenté à chaque relecture du cache : relance la recherche en cours. */
let revision = $state(0);

const days = $derived(viewDays(view, focus));
/** Jours mis en avant dans le mini-calendrier : la période affichée en vue
 * jour ou semaine, sinon seulement la semaine du jour choisi. */
const miniSelection = $derived(new Set(view === "day" || view === "week" ? days : viewDays("week", focus)));
const visibleIds = $derived(new Set(calendars.filter((c) => c.visible).map((c) => c.id)));
const visibleEvents = $derived(events.filter((e) => visibleIds.has(e.calendar_id)));
const colorOf = $derived(new Map(calendars.map((c) => [c.id, c.color])));
const writable = $derived(calendars.filter((c) => c.access_role === "owner" || c.access_role === "writer"));
/** Météo des jours à venir pour la ville choisie (rien sans ville). */
let weatherPlace = $state<WeatherPlace | null>(
  backend.demo ? { name: "Paris", latitude: 48.85, longitude: 2.35 } : savedPlace(),
);
/** Prévisions en °C, telles que reçues. */
let forecastC = $state<Map<DayKey, DayWeather>>(new Map());
let tempUnit = $state<TempUnit>(savedUnit());
/** Prévisions affichées, dans l'unité choisie. */
const weather = $derived(inUnit(forecastC, tempUnit));
/** Change chaque heure : relit les prévisions (le cache en garde 3 h). */
let weatherTick = $state(0);

$effect(() => {
  const place = weatherPlace;
  void weatherTick;
  if (!place) {
    forecastC = new Map();
    return;
  }
  if (backend.demo) {
    forecastC = demoForecast(new Date());
    return;
  }
  let stale = false;
  forecast(place)
    .then((w) => {
      if (!stale) forecastC = w;
    })
    // Hors ligne : on garde les dernières prévisions affichées, sans erreur.
    .catch(() => {});
  return () => {
    stale = true;
  };
});

function chooseWeatherPlace(place: WeatherPlace | null) {
  if (!backend.demo) savePlace(place);
  weatherPlace = place;
}

/** Suggestions de villes pendant la saisie (fictives en démo). */
function searchWeatherPlaces(query: string): Promise<PlaceSuggestion[]> {
  return backend.demo ? Promise.resolve(demoPlaces(query)) : searchPlaces(query);
}

/** Mois affiché par le mini-calendrier et ses événements (pour les points). */
let miniMonth = $state<{ year: number; month: number } | null>(null);
let miniEvents = $state<CalEvent[]>([]);
const miniDays = $derived(miniMonth ? monthGrid(miniMonth.year, miniMonth.month) : []);
const miniDots = $derived.by(() => {
  const order = new Map(calendars.map((c, i) => [c.id, i]));
  const byDay = new Map<DayKey, Set<string>>();
  for (const e of miniEvents) {
    if (!visibleIds.has(e.calendar_id) || e.kind === "working_location" || e.status === "cancelled") continue;
    for (const key of eventDays(e)) {
      const set = byDay.get(key) ?? new Set<string>();
      set.add(e.calendar_id);
      byDay.set(key, set);
    }
  }
  return new Map(
    [...byDay].map(([key, ids]) => [
      key,
      [...ids]
        .toSorted((a, b) => (order.get(a) ?? 0) - (order.get(b) ?? 0))
        .map((id) => colorOf.get(id) ?? "var(--accent)"),
    ]),
  );
});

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
    revision += 1;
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

// Événements du mois du mini-calendrier, relus avec le reste (`revision`).
$effect(() => {
  const first = miniDays[0];
  const last = miniDays[miniDays.length - 1];
  void revision;
  if (!first || !last) return;
  let stale = false;
  backend
    .eventsBetween(parseDayKey(first), addDays(parseDayKey(last), 1))
    .then((list) => {
      if (!stale) miniEvents = list;
    })
    .catch((e) => (error = String(e)));
  return () => {
    stale = true;
  };
});

$effect(() => {
  localStorage.setItem(VIEW_KEY, view);
});

const results = $derived(found === null ? null : found.filter((e) => visibleIds.has(e.calendar_id)));

// Recherche dans le cache local, 200 ms après la dernière frappe, et de
// nouveau quand les données changent (création, modification, sync).
$effect(() => {
  const q = query.trim();
  void revision;
  if (!q) {
    found = null;
    return;
  }
  let stale = false;
  const timer = setTimeout(() => {
    backend
      .searchEvents(q)
      .then((list) => {
        if (!stale) found = list;
      })
      .catch((e) => (error = String(e)));
  }, 200);
  return () => {
    stale = true;
    clearTimeout(timer);
  };
});

/** Nouvelle version : en téléchargement (progress) ou prête (ready). */
let update = $state<{ version: string; progress: number | null; ready: boolean } | null>(null);
/** Version écartée par « Plus tard » : elle s'installera à la fermeture. */
let updateLater = $state<string | null>(null);

onMount(() => {
  loadAccounts().catch((e) => (error = String(e)));
  backend.setLanguage(lang);
  backend.pendingUpdate().then((v) => {
    if (v) update = { version: v, progress: 1, ready: true };
  });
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
    // Clic sur une notification de rappel : afficher le jour de l'événement.
    backend.onReminderOpen((start) => {
      query = "";
      focus = new Date(start);
    }),
    backend.onUpdateReady((v) => (update = { version: v, progress: 1, ready: true })),
    backend.onUpdateProgress((v, progress) => (update = { version: v, progress, ready: false })),
  ];
  // Retour au premier plan : resynchroniser si la dernière date de plus d'une minute.
  const onFocus = () => {
    const last = sync?.last_success ? Date.parse(sync.last_success) : 0;
    if (accounts.length > 0 && Date.now() - last > 60_000) syncNow();
  };
  window.addEventListener("focus", onFocus);
  const weatherTimer = setInterval(() => (weatherTick += 1), 3600 * 1000);
  const stopDayIcon = keepDayIcon();
  // Fenêtre rétrécie : masquer la barre latérale ; élargie : la rouvrir.
  const media = window.matchMedia(NARROW);
  const onMedia = (e: MediaQueryListEvent) => {
    narrow = e.matches;
    sidebarOpen = !e.matches;
  };
  media.addEventListener("change", onMedia);
  return () => {
    media.removeEventListener("change", onMedia);
    window.removeEventListener("focus", onFocus);
    clearInterval(weatherTimer);
    stopDayIcon();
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

/** Agenda proposé par défaut : le dernier utilisé, sinon un agenda principal. */
function defaultCalendarId(): string {
  const last = localStorage.getItem(LAST_CALENDAR_KEY);
  if (last && writable.some((c) => c.id === last)) return last;
  return (writable.find((c) => c.primary) ?? writable[0])?.id ?? "";
}

/** Nouvel événement ; `end` vient d'un créneau tracé à la souris. */
function newEvent(start: Date = nextHalfHour(), end?: Date) {
  if (writable.length === 0) {
    error = _("Aucun agenda modifiable : connecte un compte Google.");
    return;
  }
  selected = null;
  const minutes = end ? Math.round((end.getTime() - start.getTime()) / 60000) : undefined;
  editing = { form: newForm(start, defaultCalendarId(), minutes), event: null };
}

/** Clic sur un jour du mois : 9 h ce jour-là (ou la prochaine demi-heure aujourd'hui). */
function newEventOn(day: Date) {
  const isToday = dayKey(day) === dayKey(new Date());
  const start = isToday ? nextHalfHour() : new Date(day.getFullYear(), day.getMonth(), day.getDate(), 9);
  newEvent(start);
}

function editEvent(event: CalEvent) {
  selected = null;
  editing = { form: formFromEvent(event), event };
}

async function saveEvent(form: EventForm) {
  const target = editing?.event;
  const input = formToInput(form);
  if (target) {
    // Description HTML non éditée ici : renvoyer l'originale telle quelle.
    if (target.description && descriptionHtml(target.description) !== null) input.description = target.description;
    await backend.updateEvent(target.id, input);
  } else {
    await backend.createEvent(input);
    localStorage.setItem(LAST_CALENDAR_KEY, form.calendar_id);
  }
  await load();
}

async function deleteEvent() {
  const target = editing?.event;
  if (!target) return;
  await backend.deleteEvent(target.calendar_id, target.id);
  await load();
}

function openDay(key: DayKey) {
  focus = parseDayKey(key);
  view = "day";
}

function openMonth(day: Date) {
  focus = day;
  view = "month";
}

function pick(day: Date) {
  focus = day;
  if (narrow) sidebarOpen = false;
}

function select(e: CalEvent) {
  selected = e;
  if (narrow) sidebarOpen = false;
}

// Touches des vues, traduites comme les raccourcis affichés dans l'en-tête.
const VIEW_KEYS: Record<string, ViewKind> = {
  [pgettext("raccourci de vue", "J").toLowerCase()]: "day",
  [pgettext("raccourci de vue", "S").toLowerCase()]: "week",
  [pgettext("raccourci de vue", "M").toLowerCase()]: "month",
  [pgettext("raccourci de vue", "R").toLowerCase()]: "quarter",
  [pgettext("raccourci de vue", "A").toLowerCase()]: "year",
};

function focusSearch(e: KeyboardEvent) {
  e.preventDefault();
  const field = document.getElementById("search");
  if (field instanceof HTMLInputElement) {
    field.focus();
    field.select();
  }
}

function onKeydown(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f" && !editing) return focusSearch(e);
  if ((e.ctrlKey || e.metaKey) && e.key === "," && !editing) {
    e.preventDefault();
    preferencesOpen = true;
    return;
  }
  if (e.target instanceof HTMLInputElement || e.ctrlKey || e.metaKey || e.altKey) return;
  if (selected || editing || e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement) return;
  const key = e.key.toLowerCase();
  if (e.key === "PageUp") focus = shiftFocus(view, focus, -1);
  else if (e.key === "PageDown") focus = shiftFocus(view, focus, 1);
  else if (key === "t") focus = new Date();
  else if (key === "g") document.getElementById("date-jump")?.showPopover();
  else if (e.key === "/") focusSearch(e);
  else if (key === "n") {
    e.preventDefault();
    newEvent();
  } else if (key in VIEW_KEYS) {
    view = VIEW_KEYS[key] ?? view;
    query = "";
  }
}

const showWelcome = $derived(loaded && !backend.demo && accounts.length === 0);
</script>

<svelte:window onkeydown={onKeydown} />

<div class="window" class:with-sidebar={sidebarOpen && !narrow}>
  {#if sidebarOpen}
    <Sidebar
      {accounts}
      {calendars}
      {upcoming}
      {colorOf}
      {focus}
      visibleDays={miniSelection}
      {miniDots}
      onMiniMonth={(year, month) => {
        if (miniMonth?.year !== year || miniMonth.month !== month) miniMonth = { year, month };
      }}
      {loginPending}
      onToggle={toggleCalendar}
      onSelect={select}
      onPick={pick}
      onAddAccount={addAccount}
      onToggleSidebar={() => (sidebarOpen = false)}
      onPreferences={() => (preferencesOpen = true)}
      onNew={() => newEvent()}
      {weather}
    />
    {#if narrow}
      <button class="scrim" aria-label={_("Fermer la barre latérale")} onclick={() => (sidebarOpen = false)}></button>
    {/if}
  {/if}
  <div class="content">
    <HeaderBar
      title={viewTitle(view, focus)}
      {focus}
      {view}
      demo={backend.demo}
      {sync}
      sidebarOpen={sidebarOpen && !narrow}
      {query}
      onQuery={(q) => (query = q)}
      onPrevious={() => (focus = shiftFocus(view, focus, -1))}
      onNext={() => (focus = shiftFocus(view, focus, 1))}
      onToday={() => {
        query = "";
        focus = new Date();
      }}
      onPick={(day) => (focus = day)}
      onView={(v) => (view = v)}
      onSync={syncNow}
      onNew={() => newEvent()}
      onToggleSidebar={() => (sidebarOpen = !sidebarOpen)}
    />
    <main>
      {#if error}
        <p role="alert" class="error">
          {error}
          <button class="icon-only" aria-label={_("Masquer l'erreur")} onclick={() => (error = null)}><Icon name="close" /></button>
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
      {:else if query.trim()}
        <SearchResults query={query.trim()} {results} {colorOf} onSelect={(e) => (selected = e)} />
      {:else if view === "month"}
        <MonthView {days} month={focus.getMonth() + 1} events={visibleEvents} {colorOf} onSelect={(e) => (selected = e)} onOpenDay={openDay} onCreate={newEventOn} {weather} />
      {:else if view === "quarter" || view === "year"}
        <MultiMonthView
          months={viewMonths(view, focus)}
          events={visibleEvents}
          {colorOf}
          dense={view === "year"}
          onSelect={(e) => (selected = e)}
          onOpenDay={openDay}
          onOpenMonth={openMonth}
          onCreate={newEventOn}
        />
      {:else}
        <TimeGrid {days} events={visibleEvents} {colorOf} onSelect={(e) => (selected = e)} onOpenDay={openDay} onCreate={newEvent} {weather} />
      {/if}
    </main>
  </div>
  {#if update && update.version !== updateLater}
    <UpdateBanner
      version={update.version}
      progress={update.progress}
      ready={update.ready}
      onInstall={backend.installUpdate}
      onLater={() => (updateLater = update?.version ?? null)}
    />
  {/if}
  {#if preferencesOpen}
    <Preferences
      {accounts}
      {setup}
      {loginPending}
      {weatherPlace}
      onAddAccount={addAccount}
      onCancelLogin={() => backend.cancelLogin()}
      onRemoveAccount={removeAccount}
      onOpenConfigDir={() => backend.openConfigDir()}
      onWeatherPlace={chooseWeatherPlace}
      onSearchPlaces={searchWeatherPlaces}
      {tempUnit}
      onTempUnit={(unit) => {
        tempUnit = unit;
        saveUnit(unit);
      }}
      onClose={() => (preferencesOpen = false)}
    />
  {/if}
  {#if selected}
    <EventDetails
      event={selected}
      calendar={calendars.find((c) => c.id === selected?.calendar_id)}
      onClose={() => (selected = null)}
      onOpen={(url) => backend.openExternal(url).catch((e) => (error = String(e)))}
      onEdit={writable.some((c) => c.id === selected?.calendar_id) ? () => selected && editEvent(selected) : undefined}
    />
  {/if}
  {#if editing}
    <EventEditor
      initial={editing.form}
      mode={editing.event ? "edit" : "create"}
      calendars={editing.event ? calendars.filter((c) => c.id === editing?.event?.calendar_id) : writable}
      recurring={!!editing.event?.recurring_event_id}
      richDescription={!!editing.event?.description && descriptionHtml(editing.event.description) !== null}
      onSave={saveEvent}
      onDelete={editing.event ? deleteEvent : undefined}
      onClose={() => (editing = null)}
    />
  {/if}
</div>

<style>
  .window {
    position: relative;
    display: flex;
    height: 100%;
  }

  .content {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
  }

  main {
    flex: 1;
    min-width: 0;
    min-height: 0;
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
    background: color-mix(in srgb, var(--error) 14%, transparent);
  }

  /* Fenêtre étroite : la barre latérale passe en surimpression. */
  @media (max-width: 800px) {
    .window > :global(aside) {
      position: absolute;
      inset: 0 auto 0 0;
      z-index: 5;
      box-shadow: var(--shadow);
    }
  }

  .scrim {
    position: absolute;
    inset: 0;
    z-index: 4;
    padding: 0;
    border-radius: 0;
    background: rgb(0 0 6 / 0.2);
    cursor: default;
  }
</style>
