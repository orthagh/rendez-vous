<script lang="ts">
import { parseDayKey } from "../dates";
import { _, locale } from "../i18n";
import type { DayWeather } from "../weather";
import { weatherTitle } from "../weather";
import Icon from "./Icon.svelte";

interface Props {
  weather: DayWeather | undefined;
  size?: number;
  /** Afficher aussi les températures (sinon seulement l'icône). */
  temps?: "max" | "both" | "none";
}

const { weather, size = 14, temps = "max" }: Props = $props();

// Bulle de détail au clic (popover natif, ancré au badge).
const id = $props.id();
const dayFmt = new Intl.DateTimeFormat(locale, { weekday: "long", day: "numeric", month: "long" });
</script>

{#if weather}
  <button
    class="wx {weather.kind}"
    aria-label={weatherTitle(weather)}
    popovertarget="wx-{id}"
    style:anchor-name="--wx-{id}"
  >
    <Icon name="wx-{weather.kind}" {size} />
    {#if temps !== "none"}
      <span class="t">{weather.max}°{#if temps === "both"}<span class="min">{weather.min}°</span>{/if}</span>
    {/if}
  </button>
  <div
    id="wx-{id}"
    class="detail {weather.kind}"
    popover="auto"
    role="dialog"
    aria-label={_("Météo du {date}", { date: dayFmt.format(parseDayKey(weather.day)) })}
    style:position-anchor="--wx-{id}"
  >
    <p class="date">{dayFmt.format(parseDayKey(weather.day))}</p>
    <div class="main">
      <Icon name="wx-{weather.kind}" size={30} />
      <div>
        <p class="label">{weather.label}</p>
        <p class="temps">{weather.max}°<span class="min">{weather.min}°</span></p>
      </div>
    </div>
    {#if weather.rainChance !== undefined || weather.rain || weather.wind !== undefined || weather.sunrise}
      <dl>
        {#if weather.rainChance !== undefined || weather.rain}
          <dt><Icon name="wx-rain" size={13} /> {_("Pluie")}</dt>
          <dd>
            {#if weather.rainChance !== undefined}{weather.rainChance} %{/if}{#if weather.rain}{weather.rainChance !== undefined ? " · " : ""}{weather.rain.toLocaleString(locale)} mm{/if}
          </dd>
        {/if}
        {#if weather.wind !== undefined}
          <dt><Icon name="wx-wind" size={13} /> {_("Vent")}</dt>
          <dd>{weather.wind} km/h</dd>
        {/if}
        {#if weather.sunrise && weather.sunset}
          <dt class="sunrow"><Icon name="wx-sun" size={13} /> {_("Soleil")}</dt>
          <dd>{weather.sunrise} – {weather.sunset}</dd>
        {/if}
      </dl>
    {/if}
  </div>
{/if}

<style>
  .wx {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    min-height: 0;
    margin: -2px -4px;
    padding: 2px 4px;
    border-radius: var(--radius-s);
    font-size: var(--text-2xs);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
    color: var(--fg-dim);
    letter-spacing: 0;
    text-transform: none;
  }

  /* Le soleil seul prend une couleur ; le reste reste neutre. */
  .wx.sun :global(svg),
  .wx.partly :global(svg),
  .detail.sun .main :global(svg),
  .detail.partly .main :global(svg),
  .detail .sunrow :global(svg) {
    color: #e5a50a;
  }

  .min {
    margin-left: 4px;
    color: var(--fg-faint);
  }

  /* Bulle : sous le badge, retournée si elle déborde de la fenêtre. */
  .detail {
    position-area: bottom;
    position-try-fallbacks:
      bottom span-left,
      bottom span-right,
      flip-block;
    margin: 6px 0;
    width: 220px;
    padding: 12px 14px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--popover-bg);
    color: var(--fg);
    box-shadow: 0 6px 24px rgb(0 0 6 / 0.18);
    font-size: var(--text-s);
    text-align: left;
    text-transform: none;
    letter-spacing: 0;
    font-weight: var(--weight-regular);
  }

  .detail p {
    margin: 0;
  }

  .date {
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    color: var(--fg-dim);
  }

  .date::first-letter {
    text-transform: uppercase;
  }

  .main {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 8px 0 2px;
  }

  .label {
    font-weight: var(--weight-semibold);
  }

  .temps {
    font-size: var(--text-l);
    font-weight: var(--weight-semibold);
    font-variant-numeric: tabular-nums;
  }

  .temps .min {
    font-size: var(--text-s);
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 12px;
    margin: 10px 0 0;
    padding-top: 10px;
    border-top: 1px solid var(--border);
    font-size: var(--text-xs);
  }

  dt {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--fg-dim);
  }

  dd {
    margin: 0;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
</style>
