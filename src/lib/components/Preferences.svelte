<script lang="ts">
import { _, LANGS, type LangPref, pgettext, savedLangPref, saveLangPref } from "../i18n";
import { ACCENTS, type Accent, applyAccent, applyTheme, savedAccent, savedTheme, type Theme } from "../theme";
import type { Account, GoogleSetup } from "../types";
import type { PlaceSuggestion, TempUnit, WeatherPlace } from "../weather";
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
  /** Choisit la ville de la météo (`null` : plus de météo). */
  onWeatherPlace: (place: WeatherPlace | null) => void;
  /** Villes et villages dont le nom commence par la saisie. */
  onSearchPlaces: (query: string) => Promise<PlaceSuggestion[]>;
  tempUnit: TempUnit;
  onTempUnit: (unit: TempUnit) => void;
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
  onSearchPlaces,
  tempUnit,
  onTempUnit,
  onClose,
}: Props = $props();

let dialog: HTMLDialogElement | undefined = $state();
$effect(() => {
  dialog?.showModal();
  // Le focus va au dialogue lui-même, pas au bouton Fermer.
  dialog?.focus();
});

let theme = $state<Theme>(savedTheme());
let accent = $state<Accent>(savedAccent());
const langPref = savedLangPref();
const THEMES: { value: Theme; label: string }[] = [
  { value: "system", label: pgettext("thème", "Automatique") },
  { value: "light", label: pgettext("thème", "Clair") },
  { value: "dark", label: pgettext("thème", "Sombre") },
];

// Phrase entière à traduire ; le chemin s'insère dans une balise <code>.
const [clientHintBefore = "", clientHintAfter = ""] = _(
  "Dépose le fichier client OAuth sous {path} (voir docs/GOOGLE.md).",
).split("{path}");

/** Compte dont on attend la confirmation de retrait. */
let confirmRemove = $state<string | null>(null);

/** Saisie de la ville de la météo et suggestions (`null` : rien à proposer). */
let city = $state("");
let suggestions = $state<PlaceSuggestion[] | null>(null);
let active = $state(0);
let cityError = $state<string | null>(null);

// Suggestions 250 ms après la dernière frappe, dès 2 lettres.
$effect(() => {
  const q = city.trim();
  if (q.length < 2) {
    suggestions = null;
    return;
  }
  let stale = false;
  const timer = setTimeout(() => {
    onSearchPlaces(q)
      .then((list) => {
        if (stale) return;
        suggestions = list;
        active = 0;
        cityError = null;
      })
      .catch((e) => {
        if (!stale) cityError = String(e);
      });
  }, 250);
  return () => {
    stale = true;
    clearTimeout(timer);
  };
});

function choose(place: PlaceSuggestion | undefined) {
  if (!place) return;
  onWeatherPlace(place);
  city = "";
  suggestions = null;
}

function onCityKey(e: KeyboardEvent) {
  const list = suggestions ?? [];
  if (e.key === "ArrowDown" && list.length > 0) {
    e.preventDefault();
    active = (active + 1) % list.length;
  } else if (e.key === "ArrowUp" && list.length > 0) {
    e.preventDefault();
    active = (active - 1 + list.length) % list.length;
  } else if (e.key === "Enter") {
    e.preventDefault();
    choose(list[active]);
  } else if (e.key === "Escape" && suggestions !== null) {
    // Fermer la liste, pas la fenêtre.
    e.preventDefault();
    suggestions = null;
  }
}
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<dialog bind:this={dialog} onclose={onClose} aria-labelledby="prefs-title" tabindex="-1">
  <header>
    <h2 id="prefs-title">{_("Préférences")}</h2>
    <button class="icon-only" aria-label={_("Fermer")} onclick={() => dialog?.close()}><Icon name="close" /></button>
  </header>

  <section aria-labelledby="prefs-theme">
    <h3 id="prefs-theme">{_("Apparence")}</h3>
    <div class="segmented" role="radiogroup" aria-labelledby="prefs-theme">
      {#each THEMES as t (t.value)}
        <button
          role="radio"
          aria-checked={theme === t.value}
          onclick={() => {
            theme = t.value;
            applyTheme(t.value);
          }}
        >
          <span class="swatch {t.value}" aria-hidden="true"></span>{t.label}
        </button>
      {/each}
    </div>
    <div class="accents" role="radiogroup" aria-label={_("Couleur d'accent")}>
      {#each ACCENTS as a (a.value)}
        <button
          role="radio"
          aria-checked={accent === a.value}
          aria-label={a.label}
          title={a.label}
          style:--swatch={a.color}
          onclick={() => {
            accent = a.value;
            applyAccent(a.value);
          }}
        ></button>
      {/each}
    </div>
  </section>

  <section aria-labelledby="prefs-lang">
    <h3 id="prefs-lang">{_("Langue")}</h3>
    <select
      class="entry lang"
      aria-labelledby="prefs-lang"
      value={langPref}
      onchange={(e) => {
        saveLangPref(e.currentTarget.value as LangPref);
        // L'interface se recharge dans la nouvelle langue, préférences ouvertes.
        sessionStorage.setItem("rendez-vous.reopen-preferences", "1");
        location.reload();
      }}
    >
      <option value="system">{_("Langue du système")}</option>
      {#each LANGS as l (l.value)}
        <option value={l.value}>{l.label}</option>
      {/each}
    </select>
  </section>

  <section aria-labelledby="prefs-accounts">
    <h3 id="prefs-accounts">{_("Comptes")}</h3>
    <ul class="box">
      {#each accounts as account (account.id)}
        <li>
          <span class="avatar" aria-hidden="true"><Icon name="account" /></span>
          <span class="text">
            <span class="primary">{account.label}</span>
            {#if account.needs_reauth}
              <span class="secondary warn">{_("Accès expiré")}</span>
            {:else if account.label !== account.email}
              <span class="secondary">{account.email}</span>
            {:else}
              <span class="secondary">Google</span>
            {/if}
          </span>
          {#if account.needs_reauth}
            <button disabled={loginPending} onclick={onAddAccount}>{_("Reconnecter")}</button>
          {/if}
          {#if confirmRemove === account.id}
            <button class="danger" onclick={() => onRemoveAccount(account.id)}>{_("Retirer")}</button>
            <button onclick={() => (confirmRemove = null)}>{_("Annuler")}</button>
          {:else}
            <button
              class="icon-only"
              aria-label={_("Retirer le compte {email}", { email: account.email })}
              title={_("Retirer le compte")}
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
            <span class="primary">{_("Client Google non configuré")}</span>
            <span class="secondary">{clientHintBefore}<code>{setup.client_file}</code>{clientHintAfter}</span>
          </span>
          <button onclick={onOpenConfigDir}>{_("Ouvrir le dossier")}</button>
        {:else if loginPending}
          <span class="text"><span class="primary">{_("Termine la connexion dans ton navigateur…")}</span></span>
          <button onclick={onCancelLogin}>{_("Annuler")}</button>
        {:else}
          <button class="row-button" onclick={onAddAccount}><Icon name="add" />{_("Ajouter un compte Google")}</button>
        {/if}
      </li>
    </ul>
  </section>

  <section aria-labelledby="prefs-weather">
    <h3 id="prefs-weather">{_("Météo")}</h3>
    <ul class="box">
      {#if weatherPlace}
        <li>
          <span class="avatar" aria-hidden="true"><Icon name="pin" /></span>
          <span class="text">
            <span class="primary">{weatherPlace.name}</span>
            <span class="secondary">{weatherPlace.detail ?? _("Prévisions sur 16 jours")}</span>
          </span>
          <button onclick={() => onWeatherPlace(null)}>{_("Ne plus afficher")}</button>
        </li>
      {/if}
      <li>
        <span class="text"><span class="primary" id="prefs-unit">{_("Unité")}</span></span>
        <div class="units" role="radiogroup" aria-labelledby="prefs-unit">
          <button role="radio" aria-checked={tempUnit === "c"} aria-label="Celsius" onclick={() => onTempUnit("c")}>°C</button>
          <button role="radio" aria-checked={tempUnit === "f"} aria-label="Fahrenheit" onclick={() => onTempUnit("f")}>°F</button>
        </div>
      </li>
      <li class="city">
        <input
          class="entry"
          bind:value={city}
          placeholder={weatherPlace ? _("Changer de ville ou de village…") : _("Ville ou village, ex. Lyon")}
          aria-label={_("Ville pour la météo")}
          role="combobox"
          autocomplete="off"
          spellcheck="false"
          aria-autocomplete="list"
          aria-expanded={!!suggestions?.length}
          aria-controls="city-suggestions"
          aria-activedescendant={suggestions?.length ? `city-${active}` : undefined}
          onkeydown={onCityKey}
        />
        {#if suggestions?.length}
          <ul id="city-suggestions" class="suggestions" role="listbox" aria-label={_("Villes proposées")}>
            {#each suggestions as place, i (`${place.latitude},${place.longitude}`)}
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <li
                id="city-{i}"
                role="option"
                aria-selected={i === active}
                class:active={i === active}
                onmousedown={(e) => e.preventDefault()}
                onclick={() => choose(place)}
                onmouseenter={() => (active = i)}
              >
                <span class="primary">{place.name}</span>
                <span class="secondary">{place.detail}</span>
              </li>
            {/each}
          </ul>
        {:else if suggestions}
          <p class="none">{_("Aucune ville trouvée.")}</p>
        {/if}
      </li>
    </ul>
    {#if cityError}<p class="note warn">{cityError}</p>{/if}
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

  /* Thème : trois choix côte à côte, chacun avec un aperçu. */
  .segmented {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }

  .segmented button {
    flex-direction: column;
    gap: 6px;
    padding: 10px 8px 8px;
    border-radius: var(--radius);
    background: var(--view-bg);
    box-shadow: 0 0 0 1px var(--border);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  .segmented button[aria-checked="true"] {
    box-shadow: 0 0 0 2px var(--accent-bg);
    color: var(--accent);
  }

  .lang {
    width: 100%;
  }

  /* °C / °F : petit sélecteur à deux positions. */
  .units {
    display: flex;
    padding: 2px;
    border-radius: var(--radius-s);
    background: var(--hover);
  }

  .units button {
    min-width: 44px;
    min-height: 28px;
    padding: 0 10px;
    font-weight: var(--weight-medium);
    color: var(--fg-dim);
  }

  .units button[aria-checked="true"] {
    background: var(--view-bg);
    color: var(--fg);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
  }

  /* Couleurs d'accent : une pastille par couleur, la choisie cochée. */
  .accents {
    display: flex;
    justify-content: space-between;
    margin-top: 12px;
    padding: 0 4px;
  }

  .accents button {
    width: 30px;
    min-width: 0;
    height: 30px;
    min-height: 0;
    padding: 0;
    border-radius: 50%;
    background: var(--swatch);
  }

  .accents button:hover {
    background: var(--swatch);
    transform: scale(1.08);
  }

  .accents button[aria-checked="true"] {
    box-shadow:
      0 0 0 2px var(--dialog-bg),
      0 0 0 4px var(--swatch);
    background: var(--swatch)
      url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 12 12'%3E%3Cpath d='m2.5 6.2 2.3 2.3 4.7-5' fill='none' stroke='white' stroke-width='1.8' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E")
      center / 14px no-repeat;
  }

  .swatch {
    width: 100%;
    height: 36px;
    border-radius: var(--radius-s);
    box-shadow: inset 0 0 0 1px rgb(128 128 136 / 0.3);
  }

  .swatch.light {
    background: linear-gradient(#ffffff 0 30%, #f0f0f3 30%);
  }

  .swatch.dark {
    background: linear-gradient(#1e1e21 0 30%, #26262a 30%);
  }

  .swatch.system {
    background:
      linear-gradient(135deg, transparent 50%, #26262a 50%),
      linear-gradient(#ffffff 0 30%, #f0f0f3 30%);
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

  .box > li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 52px;
    padding: 8px 12px;
  }

  .box > li + li {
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

  .box > li.add {
    padding: 4px;
  }

  .box > li.add:has(.text) {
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

  .box > li.city {
    flex-direction: column;
    align-items: stretch;
    gap: 6px;
  }

  .suggestions {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .suggestions li {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 6px 10px;
    border-radius: var(--radius-s);
    cursor: pointer;
  }

  .suggestions li.active {
    background: var(--hover);
  }

  .suggestions .secondary {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .none {
    margin: 0 10px;
    font-size: var(--text-xs);
    color: var(--fg-dim);
  }

  .note {
    margin: 8px 4px 0;
    font-size: var(--text-xs);
    color: var(--fg-dim);
  }
</style>
