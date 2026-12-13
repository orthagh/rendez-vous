<script lang="ts">
import { type DayKey, eventKey, formatStart, isAllDay, startDate } from "../dates";
import type { Account, CalEvent, Calendar, GoogleSetup } from "../types";
import Icon from "./Icon.svelte";
import MiniCalendar from "./MiniCalendar.svelte";

interface Props {
  accounts: Account[];
  calendars: Calendar[];
  /** Événements des 7 prochains jours (agendas visibles). */
  upcoming: CalEvent[];
  colorOf: Map<string, string>;
  focus: Date;
  visibleDays: Set<DayKey>;
  busyDays: Set<DayKey>;
  setup: GoogleSetup | null;
  loginPending: boolean;
  onToggle: (id: string, visible: boolean) => void;
  onSelect: (e: CalEvent) => void;
  onPick: (day: Date) => void;
  onAddAccount: () => void;
  onCancelLogin: () => void;
  onRemoveAccount: (id: string) => void;
  onToggleSidebar: () => void;
  onNew: () => void;
}

const {
  accounts,
  calendars,
  upcoming,
  colorOf,
  focus,
  visibleDays,
  busyDays,
  setup,
  loginPending,
  onToggle,
  onSelect,
  onPick,
  onAddAccount,
  onCancelLogin,
  onRemoveAccount,
  onToggleSidebar,
  onNew,
}: Props = $props();

const dayFmt = new Intl.DateTimeFormat("fr-FR", { weekday: "long", day: "numeric", month: "long" });

const soon = $derived(
  upcoming
    .filter((e) => e.status !== "cancelled" && e.kind !== "working_location")
    .toSorted((a, b) => startDate(a).getTime() - startDate(b).getTime())
    .slice(0, 8),
);

/** Agendas regroupés par compte, agenda principal d'abord. */
const groups = $derived(
  accounts.map((account) => ({
    account,
    calendars: calendars
      .filter((c) => c.account_id === account.id)
      .toSorted((a, b) => Number(b.primary) - Number(a.primary) || a.name.localeCompare(b.name, "fr")),
  })),
);

/** Compte dont on attend la confirmation de retrait. */
let confirmRemove = $state<string | null>(null);

/** Sections repliées (« À venir » ou identifiant de compte), mémorisées. */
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
    <button aria-label="Masquer la barre latérale" title="Barre latérale" class="icon-only" onclick={onToggleSidebar}><Icon name="sidebar" /></button>
    <span class="app" data-tauri-drag-region>Rendez-vous</span>
    <button aria-label="Nouvel événement" title="Nouvel événement (N)" class="icon-only" onclick={onNew}><Icon name="add" /></button>
  </div>

  <div class="content">
  <MiniCalendar {focus} visible={visibleDays} busy={busyDays} {onPick} />

  <section>
    <h2>
      <button class="section" aria-expanded={!collapsed.has("upcoming")} onclick={() => toggleSection("upcoming")}>
        <span class="caret"><Icon name="chevron-down" size={12} /></span>À venir
      </button>
    </h2>
    {#if collapsed.has("upcoming")}
      <!-- replié -->
    {:else if soon.length === 0}
      <p class="empty">Rien dans les 7 prochains jours.</p>
    {:else}
      <ul class="agenda">
        {#each soon as e (eventKey(e))}
          <li>
            <button onclick={() => onSelect(e)} style:--cal-color={colorOf.get(e.calendar_id) ?? "var(--accent)"}>
              <span class="bar" aria-hidden="true"></span>
              <span class="text">
                <span class="title">{e.title || "(Sans titre)"}</span>
                <span class="when">{dayFmt.format(startDate(e))}{isAllDay(e) ? "" : ` · ${formatStart(e)}`}</span>
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  {#each groups as { account, calendars: list } (account.id)}
    <section aria-label="Agendas de {account.email}">
      <div class="account">
        <h2 title={account.email}>
          <button class="section" aria-expanded={!collapsed.has(account.id)} onclick={() => toggleSection(account.id)}>
            <span class="caret"><Icon name="chevron-down" size={12} /></span><span class="label">{account.label}</span>
          </button>
        </h2>
        {#if confirmRemove === account.id}
          <button class="danger" onclick={() => onRemoveAccount(account.id)}>Retirer ?</button>
          <button onclick={() => (confirmRemove = null)}>Non</button>
        {:else}
          <button class="icon" aria-label="Retirer le compte {account.email}" title="Retirer le compte" onclick={() => (confirmRemove = account.id)}><Icon name="close" size={14} /></button>
        {/if}
      </div>
      {#if account.needs_reauth}
        <p class="warn">
          Accès expiré.
          <button class="link" disabled={loginPending} onclick={onAddAccount}>Reconnecter</button>
        </p>
      {/if}
      <ul class="calendars" hidden={collapsed.has(account.id)}>
        {#each list as cal (cal.id)}
          <li>
            <label style:--cal-color={cal.color}>
              <input type="checkbox" checked={cal.visible} onchange={(ev) => onToggle(cal.id, ev.currentTarget.checked)} />
              <span class="swatch" aria-hidden="true"></span>
              <span class="name">{cal.name}</span>
            </label>
          </li>
        {/each}
      </ul>
    </section>
  {/each}

  <section class="add">
    {#if setup && !setup.configured}
      <p class="hint">
        Pour connecter Google, dépose le fichier client OAuth sous
        <code>{setup.client_file}</code> (voir docs/GOOGLE.md).
      </p>
    {:else if loginPending}
      <p class="hint">Termine la connexion dans ton navigateur…</p>
      <button onclick={onCancelLogin}>Annuler</button>
    {:else}
      <button onclick={onAddAccount}><Icon name="add" />Ajouter un compte Google</button>
    {/if}
  </section>
  </div>
</aside>

<style>
  aside {
    width: 272px;
    flex: none;
    display: flex;
    flex-direction: column;
    min-height: 0;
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
    font-weight: var(--weight-semibold);
    color: var(--fg-dim);
  }

  .content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 10px 12px;
  }

  h2 {
    margin: 14px 0 2px;
    font-size: inherit;
  }

  .section {
    display: flex;
    justify-content: flex-start;
    gap: 6px;
    width: 100%;
    min-height: 28px;
    padding: 4px 6px;
    font-size: var(--text-xs);
    font-weight: var(--weight-bold);
    color: var(--fg-dim);
    text-align: left;
  }

  .section .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .caret {
    display: inline-flex;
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
  }

  .account > button {
    min-height: 26px;
    padding: 2px 8px;
    font-size: var(--text-xs);
    margin-top: 12px;
  }

  .icon {
    color: var(--fg-faint);
  }

  .danger {
    color: var(--error);
    font-weight: 600;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .empty,
  .hint,
  .warn {
    margin: 4px 8px;
    color: var(--fg-dim);
    font-size: var(--text-s);
  }

  .warn {
    color: var(--warning);
  }

  .link {
    padding: 0;
    color: var(--accent);
    text-decoration: underline;
  }

  code {
    font-size: 11px;
    overflow-wrap: anywhere;
  }

  .add {
    margin-top: 12px;
    padding: 0 4px;
  }

  .add button {
    width: 100%;
    justify-content: flex-start;
    text-align: left;
  }

  .agenda button {
    display: flex;
    align-items: stretch;
    justify-content: flex-start;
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
    font-weight: var(--weight-semibold);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .when {
    font-size: var(--text-xs);
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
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

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  input {
    accent-color: var(--cal-color);
    margin: 0;
  }

  .swatch {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--cal-color);
  }
</style>
