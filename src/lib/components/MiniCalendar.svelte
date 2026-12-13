<script lang="ts">
import { type DayKey, dayKey, monthGrid, parseDayKey } from "../dates";
import DateJump from "./DateJump.svelte";
import Icon from "./Icon.svelte";

interface Props {
  /** Jour mis en avant dans les vues. */
  focus: Date;
  /** Jours affichés par la vue courante (surlignés). */
  visible: Set<DayKey>;
  /** Jours qui ont au moins un événement. */
  busy: Set<DayKey>;
  onPick: (day: Date) => void;
}

const { focus, visible, busy, onPick }: Props = $props();

let shown = $state({ year: 0, month: 0 });
$effect.pre(() => {
  // Suivre le jour mis en avant quand il change de mois.
  shown = { year: focus.getFullYear(), month: focus.getMonth() + 1 };
});

const days = $derived(monthGrid(shown.year, shown.month));
const todayKey = dayKey(new Date());
const focusKey = $derived(dayKey(focus));
const title = $derived(
  new Intl.DateTimeFormat("fr-FR", { month: "long", year: "numeric" }).format(new Date(shown.year, shown.month - 1, 1)),
);
const initials = ["L", "M", "M", "J", "V", "S", "D"];

function shift(delta: number) {
  const d = new Date(shown.year, shown.month - 1 + delta, 1);
  shown = { year: d.getFullYear(), month: d.getMonth() + 1 };
}
</script>

<div class="mini" aria-label="Mini-calendrier">
  <div class="nav">
    <button aria-label="Mois précédent (mini-calendrier)" class="icon-only" onclick={() => shift(-1)}><Icon name="previous" /></button>
    <DateJump {title} {focus} {onPick} size="compact" />
    <button aria-label="Mois suivant (mini-calendrier)" class="icon-only" onclick={() => shift(1)}><Icon name="next" /></button>
  </div>
  <div class="grid">
    {#each initials as initial, i (i)}
      <span class="initial" aria-hidden="true">{initial}</span>
    {/each}
    {#each days as key, i (key)}
      {@const date = parseDayKey(key)}
      {@const prev = i % 7 === 0 ? undefined : days[i - 1]}
      {@const next = i % 7 === 6 ? undefined : days[i + 1]}
      <button
        class="day"
        class:other={date.getMonth() + 1 !== shown.month}
        class:in-view={visible.has(key)}
        class:band-start={visible.has(key) && !(prev && visible.has(prev))}
        class:band-end={visible.has(key) && !(next && visible.has(next))}
        class:today={key === todayKey}
        class:focus={key === focusKey}
        class:busy={busy.has(key)}
        aria-label={date.toLocaleDateString("fr-FR", { dateStyle: "full" })}
        aria-current={key === todayKey ? "date" : undefined}
        onclick={() => onPick(date)}
      >
        <span class="n">{date.getDate()}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .mini {
    padding: 4px;
  }

  .nav {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .nav > button {
    min-width: 30px;
    min-height: 28px;
    color: var(--fg-dim);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    row-gap: 2px;
    text-align: center;
  }

  .initial {
    font-size: var(--text-2xs);
    font-weight: var(--weight-semibold);
    color: var(--fg-faint);
    padding: 6px 0 4px;
  }

  /* Le bouton porte la bande de la période affichée (continue d'un jour à
   * l'autre) ; le nombre, au-dessus, porte le rond du jour choisi. */
  .day {
    position: relative;
    display: grid;
    place-items: center;
    min-height: 30px;
    padding: 0;
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
    border-radius: 999px;
  }

  .day.other {
    color: var(--fg-faint);
    font-weight: var(--weight-regular);
  }

  .n {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 999px;
  }

  .day.in-view {
    background: var(--hover);
    border-radius: 0;
  }

  .day.in-view:hover {
    background: var(--active);
  }

  .day.band-start {
    border-top-left-radius: 999px;
    border-bottom-left-radius: 999px;
  }

  .day.band-end {
    border-top-right-radius: 999px;
    border-bottom-right-radius: 999px;
  }

  .day.today {
    color: var(--accent);
    font-weight: var(--weight-bold);
  }

  .day.focus .n,
  .day.focus:hover .n {
    background: var(--accent-bg);
    color: var(--accent-fg);
  }

  .day.busy::after {
    content: "";
    position: absolute;
    left: 50%;
    bottom: 1px;
    width: 3px;
    height: 3px;
    margin-left: -1.5px;
    border-radius: 50%;
    background: currentColor;
    opacity: 0.6;
  }
</style>
