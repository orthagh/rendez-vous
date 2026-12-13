<script lang="ts">
import type { GoogleSetup } from "../types";

interface Props {
  setup: GoogleSetup | null;
  loginPending: boolean;
  onAddAccount: () => void;
  onCancelLogin: () => void;
  onOpenConfigDir: () => void;
}

const { setup, loginPending, onAddAccount, onCancelLogin, onOpenConfigDir }: Props = $props();
</script>

<section class="welcome">
  <div class="card">
    <h2>Bienvenue dans Rendez-vous</h2>
    {#if setup && !setup.configured}
      <p>
        Il manque le client OAuth Google. Crée-le dans la console Google Cloud (type « Application de bureau »),
        télécharge son fichier JSON et enregistre-le ici :
      </p>
      <p><code>{setup.client_file}</code></p>
      <p class="dim">La marche à suivre complète est dans <code>docs/GOOGLE.md</code>.</p>
      <div class="actions">
        <button class="pill" onclick={onOpenConfigDir}>Ouvrir le dossier</button>
        <button onclick={onAddAccount}>J'ai déposé le fichier</button>
      </div>
    {:else if loginPending}
      <p>Termine la connexion dans ton navigateur, puis reviens ici.</p>
      <div class="actions">
        <button onclick={onCancelLogin}>Annuler</button>
      </div>
    {:else}
      <p>
        Connecte tes comptes Google (pro, perso…) : leurs agendas, et ceux qu'on t'a partagés, s'afficheront ensemble.
      </p>
      <div class="actions">
        <button class="pill" onclick={onAddAccount}>Connecter un compte Google</button>
      </div>
    {/if}
  </div>
</section>

<style>
  .welcome {
    flex: 1;
    display: grid;
    place-items: center;
    padding: 24px;
  }

  .card {
    max-width: 460px;
    padding: 24px 28px;
    border-radius: var(--radius);
    background: var(--window-bg);
    box-shadow: var(--shadow);
  }

  h2 {
    margin-top: 0;
    font-size: 20px;
  }

  code {
    overflow-wrap: anywhere;
    font-size: 12px;
  }

  .dim {
    color: var(--fg-dim);
  }

  .actions {
    display: flex;
    gap: 8px;
    margin-top: 16px;
  }

  .actions .pill {
    padding: 8px 16px;
  }
</style>
