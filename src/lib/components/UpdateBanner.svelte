<script lang="ts">
// Nouvelle version : progression du téléchargement (barre fine), puis
// proposition de redémarrer ; sinon elle s'installe à la fermeture.
import { _ } from "../i18n";

interface Props {
  version: string;
  /** Entre 0 et 1 ; null si la taille n'est pas connue. */
  progress: number | null;
  ready: boolean;
  onInstall: () => Promise<void>;
  onLater: () => void;
}

const { version, progress, ready, onInstall, onLater }: Props = $props();

let busy = $state(false);
let error = $state("");

async function install() {
  busy = true;
  error = "";
  try {
    await onInstall();
  } catch (e) {
    error = String(e);
    busy = false;
  }
}
</script>

<div class="update" role="status" aria-label={_("Mise à jour disponible")}>
  <div class="text">
    <p class="title">
      {ready ? _("Rendez-vous {version} est prête", { version }) : _("Téléchargement de Rendez-vous {version}", { version })}
    </p>
    <p class="sub">
      {#if error}
        {error}
      {:else if busy}
        {_("Installation…")}
      {:else if ready}
        {_("Elle s'installera à la fermeture, ou tout de suite.")}
      {:else}
        {progress === null ? _("En cours…") : `${Math.round(progress * 100)} %`}
      {/if}
    </p>
  </div>
  <div class="actions">
    <button onclick={onLater} disabled={busy}>{_("Plus tard")}</button>
    {#if ready}
      <button class="pill" onclick={install} disabled={busy}>{_("Redémarrer")}</button>
    {/if}
  </div>
  {#if !ready || busy}
    <div
      class="bar"
      class:indeterminate={progress === null || busy}
      role="progressbar"
      aria-label={_("Téléchargement de la mise à jour")}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={progress === null || busy ? undefined : Math.round(progress * 100)}
    >
      <span style:width={progress === null || busy ? undefined : `${progress * 100}%`}></span>
    </div>
  {/if}
</div>

<style>
  .update {
    position: fixed;
    right: 16px;
    bottom: 16px;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 16px;
    max-width: calc(100vw - 32px);
    padding: 12px 12px 12px 16px;
    border: 1px solid var(--border);
    border-left: 4px solid var(--accent-bg);
    border-radius: var(--radius);
    background: var(--popover-bg);
    box-shadow: 0 8px 28px rgb(0 0 6 / 0.2);
    overflow: hidden;
  }

  p {
    margin: 0;
  }

  .title {
    font-weight: var(--weight-semibold);
  }

  .sub {
    font-size: var(--text-xs);
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }

  .actions {
    display: flex;
    flex: none;
    gap: 6px;
  }

  /* Barre de progression très fine, collée au bas du bandeau. */
  .bar {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 2px;
    background: color-mix(in srgb, var(--accent-bg) 18%, transparent);
  }

  .bar span {
    display: block;
    height: 100%;
    background: var(--accent-bg);
    transition: width 200ms var(--ease);
  }

  .bar.indeterminate span {
    width: 30%;
    animation: slide 1.2s var(--ease) infinite;
  }

  @keyframes slide {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(340%);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .bar.indeterminate span {
      width: 100%;
      animation: none;
      opacity: 0.5;
    }
  }
</style>
