<script lang="ts">
import { dayKey, parseDayKey } from "../dates";
import Icon from "./Icon.svelte";

interface Props {
  /** Libellé du bouton (titre de la vue). */
  title: string;
  focus: Date;
  onPick: (day: Date) => void;
}

const { title, focus, onPick }: Props = $props();

let popover: HTMLDivElement | undefined = $state();
let year = $state(0);
const months = Array.from({ length: 12 }, (_, m) =>
  new Intl.DateTimeFormat("fr-FR", { month: "short" }).format(new Date(2026, m, 1)),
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

<h1>
  <button class="title" popovertarget="date-jump" aria-label="Changer de date : {title}" title="Changer de date (G)">
    <span class="text">{title}</span>
    <span class="chevron"><Icon name="chevron-down" size={12} /></span>
  </button>
</h1>

<div id="date-jump" popover="auto" bind:this={popover} ontoggle={onToggle} aria-label="Aller à une date">
  <div class="year">
    <button aria-label="Année précédente" class="icon-only" onclick={() => (year -= 1)}><Icon name="previous" /></button>
    <strong>{year}</strong>
    <button aria-label="Année suivante" class="icon-only" onclick={() => (year += 1)}><Icon name="next" /></button>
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
      <span class="visually-hidden">Date précise</span>
      <input type="date" value={dayKey(focus)} onchange={onDateInput} />
    </label>
    <button class="pill" onclick={() => pick(new Date())}>Aujourd'hui</button>
  </div>
</div>

<style>
  h1 {
    margin: 0;
    min-width: 0;
    display: flex;
    justify-content: center;
  }

  .title {
    anchor-name: --date-jump;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    font-size: 15px;
    font-weight: 700;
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
    font-size: 11px;
    color: var(--fg-dim);
  }

  [popover] {
    position-anchor: --date-jump;
    position-area: bottom;
    margin: 6px 0 0;
    width: 260px;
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
    font-weight: 700;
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
    font: inherit;
    color: inherit;
    padding: 5px 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--view-bg);
    color-scheme: inherit;
  }
</style>
