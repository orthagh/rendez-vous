<script lang="ts">
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onMount } from "svelte";
import { _ } from "../i18n";

// Boutons réduire / agrandir / fermer de la barre de titre intégrée, dessinés
// comme ceux de Windows 11 (46 px de large, fermer en rouge au survol).
const win = isTauri() ? getCurrentWindow() : null;
let maximized = $state(false);

onMount(() => {
  if (!win) return;
  const refresh = () => win.isMaximized().then((m) => (maximized = m));
  refresh();
  const stop = win.onResized(refresh);
  return () => {
    stop.then((f) => f());
  };
});
</script>

{#if win}
  <div class="controls">
    <button aria-label={_("Réduire")} title={_("Réduire")} onclick={() => win.minimize()}>
      <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="M0 5.5h10" /></svg>
    </button>
    <button
      aria-label={maximized ? _("Restaurer") : _("Agrandir")}
      title={maximized ? _("Restaurer") : _("Agrandir")}
      onclick={() => win.toggleMaximize()}
    >
      {#if maximized}
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <path d="M2.5 2.5V1.5a1 1 0 0 1 1-1h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1h-1" /><rect x="0.5" y="2.5" width="7" height="7" rx="1" />
        </svg>
      {:else}
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><rect x="0.5" y="0.5" width="9" height="9" rx="1.5" /></svg>
      {/if}
    </button>
    <button class="close" aria-label={_("Fermer")} title={_("Fermer")} onclick={() => win.close()}>
      <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="m0.5 0.5 9 9M9.5 0.5l-9 9" /></svg>
    </button>
  </div>
{/if}

<style>
  .controls {
    display: flex;
    align-self: stretch;
    margin-left: 4px;
  }

  button {
    width: 46px;
    height: 100%;
    min-height: 0;
    border-radius: 0;
    color: var(--fg);
  }

  .close:hover {
    background: #c42b1c;
    color: #fff;
  }

  .close:active {
    background: #b22a1d;
    color: #fff;
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1;
    shape-rendering: geometricPrecision;
  }
</style>
