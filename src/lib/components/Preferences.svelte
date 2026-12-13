<script lang="ts">
import type { Account, GoogleSetup } from "../types";
import type { WeatherPlace } from "../weather";
import Icon from "./Icon.svelte";

interface Props {
  accounts: Account[];
  setup: GoogleSetup | null;
  loginPending: boolean;
  weatherPlace: WeatherPlace | null;
  onAddAccount: () => void;
  onCancelLogin: () => void;
  onRemoveAccount: (id: string) => void;
  onOpenConfigDir: () => void;
  /** Choisit la ville de la météo (`null` : plus de météo) ; renvoie l'erreur éventuelle. */
  onWeatherPlace: (name: string | null) => Promise<string | null>;
  onClose: () => void;
}

const {
  accounts,
  setup,
  loginPending,
  weatherPlace,
  onAddAccount,
  onCancelLogin,
  onRemoveAccount,
  onOpenConfigDir,
  onWeatherPlace,
  onClose,
}: Props = $props();

let dialog: HTMLDialogElement | undefined = $state();
$effect(() => {
  dialog?.showModal();
  // Le focus va au dialogue lui-même, pas au bouton Fermer.
  dialog?.focus();
});

/** Compte dont on attend la confirmation de retrait. */
let confirmRemove = $state<string | null>(null);

/** Saisie de la ville de la météo. */
let city = $state("");
let cityError = $state<string | null>(null);
let cityBusy = $state(false);

async function submitCity(e: SubmitEvent) {
  e.preventDefault();
  const name = city.trim();
  if (!name) return;
  cityBusy = true;
  cityError = await onWeatherPlace(name);
  cityBusy = false;
  if (!cityError) city = "";
}
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<dialog bind:this={dialog} onclose={onClose} aria-labelledby="prefs-title" tabindex="-1">
  <header>
    <h2 id="prefs-title">Préférences</h2>
    <button class="icon-only" aria-label="Fermer" onclick={() => dialog?.close()}><Icon name="close" /></button>
  </header>

  <section aria-labelledby="prefs-accounts">
    <h3 id="prefs-accounts">Comptes</h3>
    <ul class="box">
      {#each accounts as account (account.id)}
        <li>
          <span class="avatar" aria-hidden="true"><Icon name="account" /></span>
          <span class="text">
            <span class="primary">{account.label}</span>
            {#if account.needs_reauth}
              <span class="secondary warn">Accès expiré</span>
            {:else if account.label !== account.email}
              <span class="secondary">{account.email}</span>
            {:else}
              <span class="secondary">Google</span>
            {/if}
          </span>
          {#if account.needs_reauth}
            <button disabled={loginPending} onclick={onAddAccount}>Reconnecter</button>
          {/if}
          {#if confirmRemove === account.id}
            <button class="danger" onclick={() => onRemoveAccount(account.id)}>Retirer</button>
            <button onclick={() => (confirmRemove = null)}>Annuler</button>
          {:else}
            <button
              class="icon-only"
              aria-label="Retirer le compte {account.email}"
              title="Retirer le compte"
              onclick={() => (confirmRemove = account.id)}
            >
              <Icon name="trash" />
            </button>
          {/if}
        </li>
      {/each}
      <li class="add">
        {#if setup && !setup.configured}
          <span class="text">
            <span class="primary">Client Google non configuré</span>
            <span class="secondary">Dépose le fichier client OAuth sous <code>{setup.client_file}</code> (voir docs/GOOGLE.md).</span>
          </span>
          <button onclick={onOpenConfigDir}>Ouvrir le dossier</button>
        {:else if loginPending}
          <span class="text"><span class="primary">Termine la connexion dans ton navigateur…</span></span>
          <button onclick={onCancelLogin}>Annuler</button>
        {:else}
          <button class="row-button" onclick={onAddAccount}><Icon name="add" />Ajouter un compte Google</button>
        {/if}
      </li>
    </ul>
  </section>

  <section aria-labelledby="prefs-weather">
    <h3 id="prefs-weather">Météo</h3>
    <ul class="box">
      {#if weatherPlace}
        <li>
          <span class="avatar" aria-hidden="true"><Icon name="pin" /></span>
          <span class="text">
            <span class="primary">{weatherPlace.name}</span>
            <span class="secondary">Prévisions sur 16 jours</span>
          </span>
          <button onclick={() => onWeatherPlace(null)}>Ne plus afficher</button>
        </li>
      {/if}
      <li>
        <form onsubmit={submitCity}>
          <input
            class="entry"
            bind:value={city}
            placeholder={weatherPlace ? "Changer de ville…" : "Ville, ex. Lyon"}
            aria-label="Ville pour la météo"
            disabled={cityBusy}
          />
          <button type="submit" disabled={cityBusy || !city.trim()}>{weatherPlace ? "Changer" : "Afficher"}</button>
        </form>
      </li>
    </ul>
    <p class="note" class:warn={cityError}>
      {cityError ?? "Prévisions Open-Meteo : seule la position de la ville est envoyée, et rien sans ville choisie."}
    </p>
  </section>
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 32px));
    max-height: calc(100vh - 64px);
    border: none;
    border-radius: var(--radius);
    padding: 16px 20px 24px;
    background: var(--dialog-bg);
    color: var(--fg);
    box-shadow: var(--shadow-dialog);
  }

  dialog:focus {
    outline: none;
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.25);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }

  h2 {
    margin: 0;
    font-size: var(--text-l);
    font-weight: var(--weight-bold);
  }

  h3 {
    margin: 18px 0 8px;
    font-size: var(--text-s);
    font-weight: var(--weight-bold);
  }

  /* Liste encadrée, comme les « boxed lists » d'Adwaita. */
  .box {
    list-style: none;
    margin: 0;
    padding: 0;
    border-radius: var(--radius);
    background: var(--view-bg);
    box-shadow: 0 0 0 1px var(--border);
    overflow: hidden;
  }

  .box li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 52px;
    padding: 8px 12px;
  }

  .box li + li {
    border-top: 1px solid var(--border);
  }

  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: var(--hover);
    color: var(--fg-dim);
  }

  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .primary {
    font-weight: var(--weight-medium);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .secondary {
    font-size: var(--text-xs);
    color: var(--fg-dim);
  }

  code {
    font-size: var(--text-2xs);
    overflow-wrap: anywhere;
  }

  .warn {
    color: var(--warning);
  }

  .danger {
    color: var(--error);
    font-weight: var(--weight-semibold);
  }

  .box li.add {
    padding: 4px;
  }

  .box li.add:has(.text) {
    padding: 8px 12px;
  }

  .row-button {
    flex: 1;
    justify-content: flex-start;
    min-height: 44px;
    padding-inline: 10px;
    color: var(--accent);
    font-weight: var(--weight-medium);
  }

  form {
    flex: 1;
    display: flex;
    gap: 8px;
  }

  form input {
    flex: 1;
    min-width: 0;
  }

  .note {
    margin: 8px 4px 0;
    font-size: var(--text-xs);
    color: var(--fg-dim);
  }
</style>
