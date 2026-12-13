<script lang="ts">
import { flushSync } from "svelte";
import { type DayKey, dayKey, eventKey, formatRange, isTimed, layoutDay, parseDayKey } from "../dates";
import { _, locale, pgettext } from "../i18n";
import { placeIcon, placeRuns } from "../places";
import { spanBars, spanDates } from "../spans";
import type { CalEvent } from "../types";
import type { DayWeather } from "../weather";
import Icon from "./Icon.svelte";
import WeatherBadge from "./WeatherBadge.svelte";

interface Props {
  days: DayKey[];
  events: CalEvent[];
  colorOf: Map<string, string>;
  onSelect: (e: CalEvent) => void;
  onOpenDay: (key: DayKey) => void;
  /** Clic ou glisser dans une plage libre : nouvel événement sur ce créneau. */
  onCreate: (start: Date, end?: Date) => void;
  /** Prévisions météo des jours à venir. */
  weather: Map<DayKey, DayWeather>;
}

const { days, events, colorOf, onSelect, onOpenDay, onCreate, weather }: Props = $props();

/** Pas du glisser, en minutes. */
const SNAP = 15;
/** Créneau en cours de tracé : jour, minute d'ancrage, minute courante. */
let drag = $state<{ key: DayKey; anchor: number; current: number; moved: boolean } | null>(null);

function minuteAt(e: PointerEvent, column: HTMLElement): number {
  const y = e.clientY - column.getBoundingClientRect().top;
  return Math.max(0, Math.min(24 * 60, Math.round(((y / HOUR) * 60) / SNAP) * SNAP));
}

function startDrag(e: PointerEvent, key: DayKey) {
  if (e.button !== 0 || e.target !== e.currentTarget) return;
  const column = e.currentTarget as HTMLElement;
  column.setPointerCapture(e.pointerId);
  // Ancrage au quart d'heure inférieur.
  const y = e.clientY - column.getBoundingClientRect().top;
  const anchor = Math.min(24 * 60 - SNAP, Math.floor(((y / HOUR) * 60) / SNAP) * SNAP);
  drag = { key, anchor, current: anchor + SNAP, moved: false };
}

function moveDrag(e: PointerEvent) {
  if (!drag) return;
  const minute = minuteAt(e, e.currentTarget as HTMLElement);
  // Toujours au moins un pas, vers le haut comme vers le bas.
  const current = minute <= drag.anchor ? Math.min(minute, drag.anchor) : Math.max(minute, drag.anchor + SNAP);
  if (current !== drag.current) drag = { ...drag, current, moved: true };
}

function endDrag() {
  if (!drag) return;
  const { key, anchor, current, moved } = drag;
  drag = null;
  const at = (minutes: number) => {
    const d = parseDayKey(key);
    d.setMinutes(minutes);
    return d;
  };
  if (!moved) {
    // Simple clic : la demi-heure cliquée, durée par défaut.
    onCreate(at(Math.floor(anchor / 30) * 30));
    return;
  }
  const [from, to] = current < anchor ? [current, anchor + SNAP] : [anchor, current];
  onCreate(at(from), at(to));
}

const draftRange = $derived.by(() => {
  if (!drag?.moved) return null;
  const [from, to] = drag.current < drag.anchor ? [drag.current, drag.anchor + SNAP] : [drag.anchor, drag.current];
  return { key: drag.key, from, to };
});
const clock = (minutes: number) =>
  `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;

/** Hauteur d'une heure, en pixels : Ctrl+molette la change (gardée). */
const HOUR_KEY = "rendez-vous.hour-height";
const HOUR_MIN = 24;
const HOUR_MAX = 160;
let HOUR = $state(Math.min(HOUR_MAX, Math.max(HOUR_MIN, Number(localStorage.getItem(HOUR_KEY)) || 48)));
const hours = Array.from({ length: 24 }, (_, h) => h);
const headFmt = new Intl.DateTimeFormat(locale, { weekday: "short" });

let now = $state(new Date());
$effect(() => {
  const timer = setInterval(() => (now = new Date()), 60_000);
  return () => clearInterval(timer);
});
const todayKey = $derived(dayKey(now));
const nowMinutes = $derived(now.getHours() * 60 + now.getMinutes());

/** Journées entières et événements sur plusieurs jours : barres continues en haut. */
const banners = $derived(
  spanBars(
    events.filter((e) => !isTimed(e) && e.kind !== "working_location"),
    days,
  ),
);
const lanes = $derived(Math.max(1, ...banners.map((b) => b.lane + 1)));
/** Lieux de travail (« Bureau », « Domicile ») : bandes continues sous les dates. */
const places = $derived(placeRuns(events, days));
const isWeekend = (key: DayKey) => [0, 6].includes(parseDayKey(key).getDay());
// Hauteur minimale d'un événement : 16 px, quel que soit le zoom.
const placed = $derived(new Map(days.map((key) => [key, layoutDay(events, key, Math.ceil(960 / HOUR))])));

let scroller: HTMLDivElement | undefined = $state();
let scrolled = false;
$effect(() => {
  // Au premier affichage, montrer la journée à partir de 7 h.
  if (scroller && !scrolled) {
    scroller.scrollTop = 7 * HOUR;
    scrolled = true;
  }
});

// Ctrl+molette (ou pincement sur pavé tactile) : zoom vertical de la grille,
// centré sur l'heure sous le pointeur.
$effect(() => {
  const el = scroller;
  if (!el) return;
  const onWheel = (e: WheelEvent) => {
    if (!e.ctrlKey) return;
    e.preventDefault();
    const y = e.clientY - el.getBoundingClientRect().top;
    const minute = ((el.scrollTop + y) / HOUR) * 60;
    const next = Math.min(HOUR_MAX, Math.max(HOUR_MIN, Math.round(HOUR * Math.exp(-e.deltaY * 0.0015))));
    if (next === HOUR) return;
    // Hauteur appliquée tout de suite, pour que le défilement ne soit pas
    // borné par l'ancienne hauteur de la grille.
    flushSync(() => (HOUR = next));
    localStorage.setItem(HOUR_KEY, String(next));
    el.scrollTop = (minute / 60) * next - y;
  };
  el.addEventListener("wheel", onWheel, { passive: false });
  return () => el.removeEventListener("wheel", onWheel);
});

const px = (minutes: number) => `${(minutes / 60) * HOUR}px`;
</script>

<div class="timegrid" style:--cols={days.length} style:--hour="{HOUR}px" role="grid" aria-label={days.length === 1 ? _("Vue du jour") : _("Vue de la semaine")}>
  <div class="headwrap">
  <div class="row head" role="row">
    <div class="gutter"></div>
    {#each days as key (key)}
      {@const date = parseDayKey(key)}
      <div role="columnheader" class:weekend={isWeekend(key)}>
        <button class="dayhead" class:today={key === todayKey} onclick={() => onOpenDay(key)} aria-label={_("Afficher le {date}", { date: date.toLocaleDateString(locale, { dateStyle: "full" }) })}>
          <span class="weekday">{headFmt.format(date)}</span>
          <span class="num">{date.getDate()}</span>
        </button>
        <WeatherBadge weather={weather.get(key)} />
      </div>
    {/each}
  </div>
  {#if places.length > 0}
    <div class="row places">
      <div class="gutter"></div>
      <!-- Fond de chaque jour, sous les bandes : l'ombrage du week-end reste continu. -->
      {#each days as key, i (key)}
        <div class="place-bg" class:weekend={isWeekend(key)} style:grid-column={i + 2}></div>
      {/each}
      {#each places as run (`${run.start}-${eventKey(run.event)}`)}
        <button
          class="place"
          style:grid-column="{run.start + 2} / span {run.span}"
          style:grid-row="1"
          title={_("Lieu de travail : {title}", { title: run.title })}
          onclick={() => onSelect(run.event)}
        >
          <Icon name={placeIcon(run.title)} size={13} /><span>{run.title}</span>
        </button>
      {/each}
    </div>
  {/if}
  </div>

  <div class="row allday" role="row" style:--lanes={lanes}>
    <div class="gutter label">{pgettext("bandeau des journées entières", "Journée")}</div>
    <!-- Fond de chaque jour, sous les barres. -->
    {#each days as key, i (key)}
      <div class="allday-cell" class:weekend={isWeekend(key)} role="gridcell" style:grid-column={i + 2}></div>
    {/each}
    {#each banners as bar (`${bar.start}-${eventKey(bar.event)}`)}
      <button
        class="banner"
        class:before={bar.continuesBefore}
        class:after={bar.continuesAfter}
        style:--cal-color={colorOf.get(bar.event.calendar_id) ?? "var(--accent)"}
        style:grid-column="{bar.start + 2} / span {bar.span}"
        style:grid-row={bar.lane + 1}
        title={_("{title}, {dates}", { title: bar.event.title || _("(Sans titre)"), dates: spanDates(bar.event) })}
        onclick={() => onSelect(bar.event)}
      >
        {bar.event.title || _("(Sans titre)")}
      </button>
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
        <div
          class="column"
          class:today={key === todayKey}
          class:weekend={isWeekend(key)}
          role="gridcell"
          tabindex="-1"
          data-day={key}
          onpointerdown={(e) => startDrag(e, key)}
          onpointermove={moveDrag}
          onpointerup={endDrag}
          onpointercancel={() => (drag = null)}
        >
          {#each placed.get(key) ?? [] as p (eventKey(p.event))}
            <button
              class="event"
              class:short={p.height < 40}
              class:tentative={p.event.status === "tentative"}
              style:--cal-color={colorOf.get(p.event.calendar_id) ?? "var(--accent)"}
              style:top={px(p.top)}
              style:height={px(p.height)}
              style:left="calc({p.column} * 100% / {p.columns} + 1px)"
              style:width="calc(100% / {p.columns} - 2px)"
              onclick={() => onSelect(p.event)}
            >
              <span class="title">
                {#if p.event.conference}<span class="cam" title={_("Visio")}><Icon name="video" size={12} /></span>{/if}{p.event.title || _("(Sans titre)")}
              </span>
              <span class="time">{formatRange(p.event)}</span>
            </button>
          {/each}
          {#if draftRange?.key === key}
            <div class="draft" style:top={px(draftRange.from)} style:height={px(draftRange.to - draftRange.from)} aria-hidden="true">
              {clock(draftRange.from)} – {clock(draftRange.to)}
            </div>
          {/if}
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
  .places,
  .allday,
  .scroll {
    scrollbar-gutter: stable;
  }

  .headwrap {
    border-bottom: 1px solid var(--border);
  }

  .head,
  .places {
    overflow: hidden;
  }

  .weekend {
    background-color: var(--weekend-bg);
  }

  /* Lieux de travail : bande fine, continue sur les jours au même lieu. */
  .place-bg {
    grid-row: 1;
  }

  .places .place {
    justify-content: center;
    margin: 0 3px 6px;
    border-radius: 999px;
    background: var(--hover);
  }

  [role="columnheader"] {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 0;
    padding-bottom: 4px;
  }

  .dayhead {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-width: 0;
    padding: 8px 6px 4px;
    border-radius: var(--radius-s);
  }

  /* Météo collée à la date, alignée sur son centre. */
  [role="columnheader"] > :global(.wx) {
    margin-top: 4px;
  }

  .weekday {
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    color: var(--fg-dim);
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .num {
    display: inline-grid;
    place-items: center;
    min-width: 32px;
    height: 32px;
    border-radius: 999px;
    font-weight: var(--weight-semibold);
    font-size: var(--text-xl);
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
  }

  /* Lieu de travail : discret, comme dans Google Agenda. */
  .place {
    display: inline-flex;
    gap: 4px;
    min-width: 0;
    min-height: 0;
    padding: 1px 8px;
    font-size: var(--text-2xs);
    font-weight: var(--weight-medium);
    color: var(--fg-dim);
  }

  .place span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dayhead.today .weekday {
    color: var(--accent);
  }

  .dayhead.today .num {
    background: var(--accent-bg);
    color: var(--accent-fg);
  }

  /* Une ligne par rang de barres ; les fonds de jour couvrent toutes les lignes. */
  .allday {
    grid-template-rows: repeat(var(--lanes), minmax(26px, auto));
    border-bottom: 1px solid var(--border);
    max-height: 96px;
    overflow-y: auto;
  }

  .allday > .label,
  .allday-cell {
    grid-row: 1 / -1;
  }

  .label {
    font-size: var(--text-2xs);
    color: var(--fg-dim);
    padding: 4px;
    text-align: right;
  }

  .allday-cell {
    border-left: 1px solid var(--border);
  }

  .banner {
    display: block;
    align-self: center;
    min-height: 0;
    margin: 2px 3px;
    padding: 2px 8px;
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    border-radius: var(--radius-s);
    background: var(--event-bg-strong);
    color: var(--event-fg);
  }

  /* Barre qui commence avant la vue ou continue après : bord droit. */
  .banner.before {
    margin-left: 0;
    border-top-left-radius: 0;
    border-bottom-left-radius: 0;
  }

  .banner.after {
    margin-right: 0;
    border-top-right-radius: 0;
    border-bottom-right-radius: 0;
  }

  .banner:hover {
    background: color-mix(in srgb, var(--cal-color) 40%, var(--view-bg));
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
    right: 8px;
    transform: translateY(-50%);
    font-size: var(--text-2xs);
    color: var(--fg-faint);
    font-variant-numeric: tabular-nums;
  }

  .column {
    user-select: none;
    position: relative;
    cursor: cell;
    border-left: 1px solid var(--border);
    background-image: linear-gradient(to bottom, var(--border) 1px, transparent 1px);
    background-size: 100% var(--hour);
  }

  .column:focus {
    outline: none;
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
    font-size: var(--text-xs);
    line-height: 1.3;
    border-radius: var(--radius-s);
    border-left: 3px solid var(--cal-color);
    background: var(--event-bg);
    color: var(--event-fg);
  }

  .event:hover {
    background: var(--event-bg-hover);
  }

  .event.tentative {
    background: repeating-linear-gradient(
      135deg,
      color-mix(in srgb, var(--cal-color) 18%, var(--view-bg)) 0 6px,
      var(--view-bg) 6px 12px
    );
  }

  .cam {
    display: inline-flex;
    vertical-align: -2px;
    margin-right: 4px;
  }

  .event .title {
    font-weight: var(--weight-semibold);
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .event .time {
    opacity: 0.8;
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
    background: var(--now);
    pointer-events: none;
  }

  .draft {
    position: absolute;
    left: 2px;
    right: 4px;
    padding: 2px 6px;
    border-radius: var(--radius-s);
    background: color-mix(in srgb, var(--accent-bg) 22%, transparent);
    border: 1px solid var(--accent-bg);
    color: var(--accent);
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    font-variant-numeric: tabular-nums;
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
    background: var(--now);
  }

  /* Semaine en fenêtre étroite : on ne garde que les titres. */
  /* Colonnes étroites : l'icône seule, sans la température. */
  @container (max-width: 760px) {
    [role="columnheader"] :global(.wx .t) {
      display: none;
    }
  }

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
