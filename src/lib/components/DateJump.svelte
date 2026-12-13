<script lang="ts">
import { dayKey, parseDayKey } from "../dates";
import { _, locale } from "../i18n";
import Icon from "./Icon.svelte";

interface Props {
  /** Libellé du bouton (titre de la vue). */
  title: string;
  focus: Date;
  onPick: (day: Date) => void;
  /** `large` : titre de la barre d'en-tête ; `compact` : mini-calendrier. */
  size?: "large" | "compact";
}

const { title, focus, onPick, size = "large" }: Props = $props();

let popover: HTMLDivElement | undefined = $state();
let year = $state(0);
const months = Array.from({ length: 12 }, (_, m) =>
  new Intl.DateTimeFormat(locale, { month: "short" }).format(new Date(2026, m, 1)),
);
const currentMonth = $derived(focus.getMonth());
const currentYear = $derived(focus.getFullYear());
const now = new Date();

function onToggle(e: ToggleEvent) {
  if (e.newState === "open") year = focus.getFullYear();
}

function pick(day: Date) {
  onPick(day);
  popover?.hidePopover();
}

/** Même jour du mois choisi, ramené au dernier jour si besoin (31 → 30). */
function pickMonth(month: number) {
  const last = new Date(year, month + 1, 0).getDate();
  pick(new Date(year, month, Math.min(focus.getDate(), last)));
}

function onDateInput(e: Event) {
  const value = (e.currentTarget as HTMLInputElement).value;
  if (value) pick(parseDayKey(value));
}
</script>

<h1 class={size}>
  <button class="title" popovertarget="date-jump" aria-label={_("Changer de date : {title}", { title })} title={_("Changer de date (G)")}>
    <span class="text">{title}</span>
    <span class="chevron"><Icon name="chevron-down" size={12} /></span>
  </button>
</h1>

<div id="date-jump" popover="auto" bind:this={popover} ontoggle={onToggle} aria-label={_("Aller à une date")}>
  <div class="year">
    <button aria-label={_("Année précédente")} class="icon-only" onclick={() => (year -= 1)}><Icon name="previous" /></button>
    <strong>{year}</strong>
    <button aria-label={_("Année suivante")} class="icon-only" onclick={() => (year += 1)}><Icon name="next" /></button>
  </div>
  <div class="months">
    {#each months as name, m (m)}
      <button
        class:current={m === currentMonth && year === currentYear}
        class:now={m === now.getMonth() && year === now.getFullYear()}
        onclick={() => pickMonth(m)}
      >
        {name}
      </button>
    {/each}
  </div>
  <div class="footer">
    <label>
      <span class="visually-hidden">{_("Date précise")}</span>
      <input type="date" value={dayKey(focus)} onchange={onDateInput} />
    </label>
    <button class="pill" onclick={() => pick(new Date())}>{_("Aujourd'hui")}</button>
  </div>
</div>

<style>
  h1 {
    margin: 0;
    min-width: 0;
    display: flex;
    font-size: inherit;
  }

  .title {
    anchor-name: --date-jump;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    padding-inline: 8px;
  }

  .large .title {
    font-size: var(--text-xl);
    font-weight: var(--weight-bold);
    letter-spacing: -0.015em;
  }

  .compact .title {
    font-size: var(--text-m);
    font-weight: var(--weight-semibold);
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .text::first-letter {
    text-transform: uppercase;
  }

  .chevron {
    display: inline-flex;
    color: var(--fg-dim);
  }

  [popover] {
    position-anchor: --date-jump;
    position-area: bottom;
    margin: 6px 0 0;
    width: 264px;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius-l);
    background: var(--popover-bg);
    color: var(--fg);
    box-shadow: var(--shadow);
  }

  .year {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 6px;
  }

  .months {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 4px;
  }

  .months button {
    padding: 8px 0;
    text-transform: capitalize;
  }

  .months button.now {
    color: var(--accent);
    font-weight: var(--weight-bold);
  }

  .months button.current {
    background: var(--accent-bg);
    color: var(--accent-fg);
  }

  .footer {
    display: flex;
    gap: 6px;
    margin-top: 10px;
  }

  input[type="date"] {
    flex: 1;
    min-width: 0;
    padding: 5px 8px;
    border: none;
    border-radius: var(--radius-s);
    background: var(--entry-bg);
    color-scheme: inherit;
  }
</style>
