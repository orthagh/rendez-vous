<script lang="ts">
import { addDays, type DayKey, dayKey, eventKey, formatStart, isAllDay, startDate } from "../dates";
import { _, locale, pgettext } from "../i18n";
import type { Account, CalEvent, Calendar } from "../types";
import type { DayWeather } from "../weather";
import Icon from "./Icon.svelte";
import MiniCalendar from "./MiniCalendar.svelte";
import WeatherBadge from "./WeatherBadge.svelte";

interface Props {
  accounts: Account[];
  calendars: Calendar[];
  /** Événements des 7 prochains jours (agendas visibles). */
  upcoming: CalEvent[];
  colorOf: Map<string, string>;
  focus: Date;
  visibleDays: Set<DayKey>;
  /** Points du mini-calendrier : couleurs des agendas occupés, par jour. */
  miniDots: Map<DayKey, string[]>;
  onMiniMonth: (year: number, month: number) => void;
  loginPending: boolean;
  onToggle: (id: string, visible: boolean) => void;
  onSelect: (e: CalEvent) => void;
  /** Prévisions météo des jours à venir. */
  weather: Map<DayKey, DayWeather>;
  onPick: (day: Date) => void;
  /** Reconnexion d'un compte dont l'accès a expiré. */
  onAddAccount: () => void;
  onToggleSidebar: () => void;
  onPreferences: () => void;
  onNew: () => void;
}

const {
  accounts,
  calendars,
  upcoming,
  colorOf,
  focus,
  visibleDays,
  miniDots,
  onMiniMonth,
  loginPending,
  onToggle,
  onSelect,
  onPick,
  onAddAccount,
  onToggleSidebar,
  onPreferences,
  onNew,
  weather,
}: Props = $props();

const dayFmt = new Intl.DateTimeFormat(locale, { weekday: "long", day: "numeric", month: "long" });

const soon = $derived(
  upcoming
    .filter((e) => e.status !== "cancelled" && e.kind !== "working_location")
    .toSorted((a, b) => startDate(a).getTime() - startDate(b).getTime())
    .slice(0, 8),
);

/** « À venir » regroupé par jour : la date n'est écrite qu'une fois. */
const soonByDay = $derived.by(() => {
  const today = dayKey(new Date());
  const tomorrow = dayKey(addDays(new Date(), 1));
  const out: { key: string; label: string; events: CalEvent[] }[] = [];
  for (const e of soon) {
    const key = dayKey(startDate(e));
    const last = out.at(-1);
    if (last?.key === key) last.events.push(e);
    else {
      const label = key === today ? _("Aujourd'hui") : key === tomorrow ? _("Demain") : dayFmt.format(startDate(e));
      out.push({ key, label, events: [e] });
    }
  }
  return out;
});

/** Agendas regroupés par compte, agenda principal d'abord. */
const groups = $derived(
  accounts.map((account) => ({
    account,
    calendars: calendars
      .filter((c) => c.account_id === account.id)
      .toSorted((a, b) => Number(b.primary) - Number(a.primary) || a.name.localeCompare(b.name, locale)),
  })),
);

/** Sections repliées (« À venir », « Agendas » ou identifiant de compte), mémorisées. */
const COLLAPSED_KEY = "rendez-vous.collapsed";
let collapsed = $state<Set<string>>(new Set(JSON.parse(localStorage.getItem(COLLAPSED_KEY) ?? "[]") as string[]));

function toggleSection(id: string) {
  const next = new Set(collapsed);
  if (!next.delete(id)) next.add(id);
  collapsed = next;
  localStorage.setItem(COLLAPSED_KEY, JSON.stringify([...next]));
}
</script>

<aside>
  <div class="top" data-tauri-drag-region>
    <button aria-label={_("Masquer la barre latérale")} title={_("Barre latérale")} class="icon-only" onclick={onToggleSidebar}><Icon name="sidebar" /></button>
    <span class="app" data-tauri-drag-region>Rendez-vous</span>
    <button aria-label={_("Préférences")} title={_("Préférences (Ctrl+,)")} class="icon-only" onclick={onPreferences}><Icon name="preferences" /></button>
    <button aria-label={_("Nouvel événement")} title={_("Nouvel événement (N)")} class="icon-only suggested" onclick={onNew}><Icon name="add" /></button>
  </div>

  <div class="content">
  <MiniCalendar {focus} visible={visibleDays} dots={miniDots} {onPick} onMonth={onMiniMonth} />

  <section>
    <h2>
      <button class="section" aria-expanded={!collapsed.has("upcoming")} onclick={() => toggleSection("upcoming")}>
        <span class="caret"><Icon name="chevron-down" size={12} /></span>{_("À venir")}
      </button>
    </h2>
    {#if collapsed.has("upcoming")}
      <!-- replié -->
    {:else if soon.length === 0}
      <p class="empty">{_("Rien dans les 7 prochains jours.")}</p>
    {:else}
      {#each soonByDay as day (day.key)}
        <h3 class="day">
          <span class="label">{day.label}</span>
          <WeatherBadge weather={weather.get(day.key)} temps="both" />
        </h3>
        <ul class="agenda">
          {#each day.events as e (eventKey(e))}
            <li>
              <button
                onclick={() => onSelect(e)}
                style:--cal-color={colorOf.get(e.calendar_id) ?? "var(--accent)"}
                aria-label={isAllDay(e)
                  ? _("{title}, {day}", { title: e.title || _("(Sans titre)"), day: day.label })
                  : _("{title}, {day} à {time}", { title: e.title || _("(Sans titre)"), day: day.label, time: formatStart(e) })}
              >
                <span class="time">{isAllDay(e) ? pgettext("événement sur toute la journée", "Journée") : formatStart(e)}</span>
                <span class="bar" aria-hidden="true"></span>
                <span class="title">{e.title || _("(Sans titre)")}</span>
                {#if e.conference}<span class="cam" title={_("Visio")}><Icon name="video" size={13} /></span>{/if}
              </button>
            </li>
          {/each}
        </ul>
      {/each}
    {/if}
  </section>

  <h2>
    <button class="section" aria-expanded={!collapsed.has("calendars")} onclick={() => toggleSection("calendars")}>
      <span class="caret"><Icon name="chevron-down" size={12} /></span>{_("Agendas")}
    </button>
  </h2>

  {#each collapsed.has("calendars") ? [] : groups as { account, calendars: list } (account.id)}
    <section aria-label={_("Agendas de {email}", { email: account.email })}>
      <div class="account">
        <h2 title={account.email}>
          <button class="section account-name" aria-expanded={!collapsed.has(account.id)} onclick={() => toggleSection(account.id)}>
            <span class="caret"><Icon name="chevron-down" size={12} /></span><span class="label">{account.label}</span>
          </button>
        </h2>
      </div>
      {#if account.needs_reauth}
        <p class="warn">
          {_("Accès expiré.")}
          <button class="link" disabled={loginPending} onclick={onAddAccount}>{_("Reconnecter")}</button>
        </p>
      {/if}
      <ul class="calendars" hidden={collapsed.has(account.id)}>
        {#each list as cal (cal.id)}
          <li>
            <label style:--cal-color={cal.color}>
              <input type="checkbox" checked={cal.visible} onchange={(ev) => onToggle(cal.id, ev.currentTarget.checked)} />
              <span class="name">{cal.name}</span>
            </label>
          </li>
        {/each}
      </ul>
    </section>
  {/each}

  </div>
</aside>

<style>
  /* Hiérarchie : titres de section en petites capitales, comptes en
   * sous-titres, jours en libellés, puis les lignes (13 px). */
  aside {
    width: 272px;
    flex: none;
    display: flex;
    flex-direction: column;
    min-height: 0;
    font-size: var(--text-s);
    background: var(--sidebar-bg);
    border-right: 1px solid var(--border);
  }

  .top {
    flex: none;
    display: flex;
    align-items: center;
    gap: 2px;
    height: var(--header-height);
    padding: 0 8px 0 10px;
  }

  .app {
    flex: 1;
    align-self: stretch;
    display: flex;
    align-items: center;
    padding-left: 6px;
    font-size: var(--text-m);
    font-weight: var(--weight-bold);
    letter-spacing: -0.01em;
  }

  .content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 10px 16px;
  }

  h2 {
    margin: 18px 0 2px;
    font-size: inherit;
  }

  .section {
    font-size: var(--text-2xs);
    font-weight: var(--weight-bold);
    color: var(--accent);
    text-transform: uppercase;
    letter-spacing: 0.07em;
  }

  /* Titres de section (« À venir », « Agendas ») : bandeau teinté à l'accent. */
  .section:not(.account-name) {
    min-height: 26px;
    border-radius: var(--radius-s);
    background: var(--selected);
  }

  .section:not(.account-name):hover {
    background: color-mix(in srgb, var(--accent-bg) 22%, transparent);
  }

  .section {
    display: flex;
    justify-content: flex-start;
    gap: 4px;
    width: 100%;
    min-height: 26px;
    padding: 3px 8px 3px 6px;
    text-align: left;
  }

  /* Nom de compte : sous-titre, en casse normale. */
  .section.account-name {
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    color: var(--fg-dim);
    text-transform: none;
    letter-spacing: 0;
  }

  .section .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .caret {
    display: inline-flex;
    opacity: 0.7;
    transition: transform 160ms var(--ease);
  }

  .section[aria-expanded="false"] .caret {
    transform: rotate(-90deg);
  }

  .account {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .account h2 {
    flex: 1;
    min-width: 0;
    margin-top: 8px;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .empty,
  .warn {
    margin: 4px 8px;
    color: var(--fg-dim);
  }

  .warn {
    color: var(--warning);
  }

  .link {
    padding: 0;
    color: var(--accent);
    text-decoration: underline;
  }

  /* « À venir » : un libellé par jour (et sa météo), puis heure · barre · titre. */
  .day {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 10px 8px 2px;
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    color: var(--accent);
  }

  .day .label::first-letter {
    text-transform: uppercase;
  }

  .agenda button {
    display: grid;
    grid-template-columns: 46px 3px minmax(0, 1fr) auto;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 28px;
    padding: 3px 8px;
    text-align: left;
  }

  .time {
    font-size: var(--text-xs);
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }

  .bar {
    align-self: stretch;
    border-radius: 2px;
    background: var(--cal-color);
  }

  .title {
    font-weight: var(--weight-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cam {
    display: inline-flex;
    color: var(--fg-dim);
  }

  /* Agendas : case à cocher aux couleurs de l'agenda. */
  label {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 30px;
    padding: 4px 8px 4px 22px;
    border-radius: var(--radius-s);
    cursor: pointer;
  }

  label:hover {
    background: var(--hover);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  input[type="checkbox"] {
    appearance: none;
    flex: none;
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    margin: 0;
    border: 2px solid var(--cal-color);
    border-radius: 5px;
    cursor: pointer;
    transition: background 120ms var(--ease);
  }

  input[type="checkbox"]:checked {
    background: var(--cal-color)
      url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 12 12'%3E%3Cpath d='m2.5 6.2 2.3 2.3 4.7-5' fill='none' stroke='white' stroke-width='1.8' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E")
      center / 12px no-repeat;
  }

  input[type="checkbox"]:focus-visible {
    outline: 2px solid color-mix(in srgb, var(--accent-bg) 60%, transparent);
    outline-offset: 2px;
  }
</style>
