<script lang="ts">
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
</script>

{#if weather}
  <span class="wx {weather.kind}" title={weatherTitle(weather)} aria-label={weatherTitle(weather)} role="img">
    <Icon name="wx-{weather.kind}" {size} />
    {#if temps !== "none"}
      <span class="t">{weather.max}°{#if temps === "both"}<span class="min">{weather.min}°</span>{/if}</span>
    {/if}
  </span>
{/if}

<style>
  .wx {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: var(--text-2xs);
    font-weight: var(--weight-medium);
    font-variant-numeric: tabular-nums;
    color: var(--fg-dim);
    letter-spacing: 0;
    text-transform: none;
  }

  /* Le soleil seul prend une couleur ; le reste reste neutre. */
  .sun :global(svg),
  .partly :global(svg) {
    color: #e5a50a;
  }

  .min {
    margin-left: 4px;
    color: var(--fg-faint);
  }
</style>
