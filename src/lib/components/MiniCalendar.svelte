<script lang="ts">
import { type DayKey, dayKey, monthGrid, parseDayKey } from "../dates";
import { _, locale, pgettext } from "../i18n";
import DateJump from "./DateJump.svelte";
import Icon from "./Icon.svelte";

interface Props {
  /** Jour mis en avant dans les vues. */
  focus: Date;
  /** Jours affichés par la vue courante (surlignés). */
  visible: Set<DayKey>;
  /** Couleurs des agendas qui ont un événement, par jour. */
  dots: Map<DayKey, string[]>;
  onPick: (day: Date) => void;
  /** Mois affiché, pour charger ses événements. */
  onMonth: (year: number, month: number) => void;
}

const { focus, visible, dots, onPick, onMonth }: Props = $props();
/** Au-delà, les points ne tiennent plus sous le numéro. */
const MAX_DOTS = 4;

let shown = $state({ year: 0, month: 0 });
$effect.pre(() => {
  // Suivre le jour mis en avant quand il change de mois.
  shown = { year: focus.getFullYear(), month: focus.getMonth() + 1 };
});

$effect(() => onMonth(shown.year, shown.month));

const days = $derived(monthGrid(shown.year, shown.month));
const todayKey = dayKey(new Date());
const focusKey = $derived(dayKey(focus));
const title = $derived(
  new Intl.DateTimeFormat(locale, { month: "long", year: "numeric" }).format(new Date(shown.year, shown.month - 1, 1)),
);
const initials = [
  pgettext("initiale de lundi", "L"),
  pgettext("initiale de mardi", "M"),
  pgettext("initiale de mercredi", "M"),
  pgettext("initiale de jeudi", "J"),
  pgettext("initiale de vendredi", "V"),
  pgettext("initiale de samedi", "S"),
  pgettext("initiale de dimanche", "D"),
];

function shift(delta: number) {
  const d = new Date(shown.year, shown.month - 1 + delta, 1);
  shown = { year: d.getFullYear(), month: d.getMonth() + 1 };
}
</script>

<div class="mini" aria-label={_("Mini-calendrier")}>
  <div class="nav">
    <button aria-label={_("Mois précédent (mini-calendrier)")} class="icon-only" onclick={() => shift(-1)}><Icon name="previous" /></button>
    <DateJump {title} {focus} {onPick} size="compact" />
    <button aria-label={_("Mois suivant (mini-calendrier)")} class="icon-only" onclick={() => shift(1)}><Icon name="next" /></button>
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
        aria-label={date.toLocaleDateString(locale, { dateStyle: "full" })}
        aria-current={key === todayKey ? "date" : undefined}
        onclick={() => onPick(date)}
      >
        <span class="n">{date.getDate()}</span>
        <span class="dots" aria-hidden="true">
          {#each (dots.get(key) ?? []).slice(0, MAX_DOTS) as color, j (j)}
            <span style:background={color}></span>
          {/each}
        </span>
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
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    min-height: 34px;
    padding: 1px 0 0;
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
    width: 26px;
    height: 26px;
    border-radius: 999px;
  }

  /* Période affichée : bande teintée à l'accent. */
  .day.in-view {
    background: var(--selected);
    border-radius: 0;
  }

  .day.in-view:hover {
    background: color-mix(in srgb, var(--accent-bg) 24%, transparent);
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

  /* Un point par agenda qui a un événement ce jour-là. */
  .dots {
    display: flex;
    gap: 2px;
    height: 4px;
  }

  .dots span {
    width: 4px;
    height: 4px;
    border-radius: 50%;
  }

  .day.other .dots {
    opacity: 0.5;
  }
</style>
