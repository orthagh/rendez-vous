<script lang="ts">
// Nouvelle version téléchargée : proposer de redémarrer, sinon elle
// s'installe d'elle-même à la fermeture de l'appli.
interface Props {
  version: string;
  onInstall: () => Promise<void>;
  onLater: () => void;
}

const { version, onInstall, onLater }: Props = $props();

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

<div class="update" role="status" aria-label="Mise à jour disponible">
  <div class="text">
    <p class="title">Rendez-vous {version} est prête</p>
    <p class="sub">
      {#if error}
        {error}
      {:else if busy}
        Installation…
      {:else}
        Elle s'installera à la fermeture, ou tout de suite.
      {/if}
    </p>
  </div>
  <div class="actions">
    <button onclick={onLater} disabled={busy}>Plus tard</button>
    <button class="pill" onclick={install} disabled={busy}>Redémarrer</button>
  </div>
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
  }

  .actions {
    display: flex;
    flex: none;
    gap: 6px;
  }
</style>
