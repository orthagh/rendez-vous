<script lang="ts">
import type { ViewKind } from "../dates";
import { _, locale, pgettext } from "../i18n";
import type { SyncStatus } from "../types";
import DateJump from "./DateJump.svelte";
import Icon from "./Icon.svelte";
import WindowControls from "./WindowControls.svelte";

interface Props {
  title: string;
  focus: Date;
  view: ViewKind;
  demo: boolean;
  sync: SyncStatus | null;
  /** Barre latérale visible : ses boutons et le titre y sont déjà. */
  sidebarOpen: boolean;
  query: string;
  onQuery: (query: string) => void;
  onPrevious: () => void;
  onNext: () => void;
  onToday: () => void;
  onPick: (day: Date) => void;
  onView: (view: ViewKind) => void;
  onSync: () => void;
  onNew: () => void;
  onToggleSidebar: () => void;
}

const {
  title,
  focus,
  view,
  demo,
  sync,
  sidebarOpen,
  query,
  onQuery,
  onPrevious,
  onNext,
  onToday,
  onPick,
  onView,
  onSync,
  onNew,
  onToggleSidebar,
}: Props = $props();

const views: { kind: ViewKind; label: string; key: string }[] = [
  { kind: "day", label: _("Jour"), key: pgettext("raccourci de vue", "J") },
  { kind: "week", label: _("Semaine"), key: pgettext("raccourci de vue", "S") },
  { kind: "month", label: _("Mois"), key: pgettext("raccourci de vue", "M") },
  { kind: "quarter", label: _("Trimestre"), key: pgettext("raccourci de vue", "R") },
  { kind: "year", label: _("Année"), key: pgettext("raccourci de vue", "A") },
];

const timeFmt = new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit" });
const syncLabel = $derived.by(() => {
  if (!sync) return _("Synchroniser");
  if (sync.running) return _("Synchronisation…");
  if (sync.errors.length > 0) return _("Erreur de synchronisation : {errors}", { errors: sync.errors.join(" ; ") });
  if (sync.last_success) return _("Synchronisé à {time}", { time: timeFmt.format(new Date(sync.last_success)) });
  return _("Synchroniser");
});
const syncProblem = $derived(!!sync && (sync.errors.length > 0 || sync.needs_reauth.length > 0));
</script>

<header>
<div class="bar" data-tauri-drag-region>
  <div class="start" data-tauri-drag-region>
    {#if !sidebarOpen}
      <div class="group" data-tauri-drag-region>
        <button aria-label={_("Afficher la barre latérale")} title={_("Barre latérale")} class="icon-only" onclick={onToggleSidebar}><Icon name="sidebar" /></button>
        <button aria-label={_("Nouvel événement")} title={_("Nouvel événement (N)")} class="icon-only suggested" onclick={onNew}><Icon name="add" /></button>
      </div>
    {/if}
    <div class="group nav" data-tauri-drag-region>
      <button class="today" onclick={onToday} title={_("Aujourd'hui (T)")} aria-label={_("Aujourd'hui")}>
        <span class="today-label">{_("Aujourd'hui")}</span><span class="today-icon"><Icon name="calendar" /></span>
      </button>
      <button aria-label={_("Période précédente")} title={_("Période précédente (Page précédente)")} class="icon-only" onclick={onPrevious}><Icon name="previous" /></button>
      <button aria-label={_("Période suivante")} title={_("Période suivante (Page suivante)")} class="icon-only" onclick={onNext}><Icon name="next" /></button>
    </div>
    {#if !sidebarOpen}
      <div class="title"><DateJump {title} {focus} {onPick} /></div>
    {/if}
  </div>
  <div class="center" data-tauri-drag-region>
    <div class="switcher" role="radiogroup" aria-label={pgettext("sélecteur d'affichage", "Vue")}>
      {#each views as v (v.kind)}
        <button
          role="radio"
          aria-checked={view === v.kind && !query}
          class:active={view === v.kind && !query}
          title="{v.label} ({v.key})"
          onclick={() => {
            onQuery("");
            onView(v.kind);
          }}
        >
          <span class="full">{v.label}</span><span class="short" aria-hidden="true">{v.key}</span>
        </button>
      {/each}
    </div>
  </div>
  <div class="end" class:demo data-tauri-drag-region>
    {#if demo}<span class="badge" title={_("Hors de Tauri : données fictives")}>{_("Démo")}</span>{/if}
    <label class="search">
      <Icon name="search" size={15} />
      <input
        id="search"
        class="entry"
        type="search"
        placeholder={_("Rechercher")}
        aria-label={_("Rechercher un événement")}
        title={_("Rechercher (Ctrl+F)")}
        autocomplete="off"
        spellcheck="false"
        value={query}
        oninput={(e) => onQuery(e.currentTarget.value)}
        onkeydown={(e) => {
          if (e.key === "Escape") {
            onQuery("");
            e.currentTarget.blur();
          }
        }}
      />
    </label>
    <button
      class="sync icon-only"
      class:running={sync?.running}
      class:problem={syncProblem}
      aria-label={syncLabel}
      title={syncLabel}
      disabled={sync?.running}
      onclick={onSync}
    >
      <Icon name="refresh" />
    </button>
    <WindowControls />
  </div>
</div>
</header>

<style>
  /* Trois zones : navigation à gauche, sélecteur de vue au centre exact,
   * recherche et contrôles de fenêtre à droite. */
  /* Les seuils suivent la largeur de l'en-tête, pas celle de la fenêtre :
   * la barre latérale ouverte lui prend 272 px. */
  header {
    container: header / inline-size;
    background: var(--headerbar-bg);
    border-bottom: 1px solid var(--border);
  }

  /* La zone de droite ne se comprime jamais sous son contenu : sans place
   * pour centrer, le sélecteur se décale plutôt que de chevaucher la recherche. */
  .bar {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto minmax(max-content, 1fr);
    align-items: center;
    gap: 12px;
    height: var(--header-height);
    padding-left: 10px;
  }

  .start,
  .end {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    align-self: stretch;
  }

  .end {
    justify-content: flex-end;
  }

  /* Hors de Tauri, pas de boutons de fenêtre au bord droit. */
  .end.demo {
    padding-right: 8px;
  }

  .center {
    display: flex;
    justify-content: center;
  }

  /* Groupes de boutons : jamais rétrécis (ils déborderaient sur le voisin) ;
   * c'est le titre qui cède la place, avec des points de suspension. */
  .group {
    display: flex;
    flex: none;
    align-items: center;
    gap: 2px;
  }

  .nav .today {
    font-weight: var(--weight-semibold);
    padding-inline: 12px;
    color: var(--accent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent-bg) 45%, transparent);
    margin-right: 6px;
  }

  .title {
    min-width: 0;
  }


  .search {
    position: relative;
    display: flex;
    align-items: center;
    color: var(--fg-dim);
  }

  .search :global(svg) {
    position: absolute;
    left: 10px;
    pointer-events: none;
  }

  .search input {
    width: 180px;
    padding-left: 32px;
    transition: width 160ms var(--ease);
  }

  .search input:focus,
  .search input:not(:placeholder-shown) {
    width: 240px;
  }

  .switcher {
    display: flex;
    padding: 3px;
    border-radius: var(--radius);
    background: var(--entry-bg);
  }

  .switcher button {
    min-height: 28px;
    padding: 3px 12px;
    font-size: var(--text-s);
    font-weight: var(--weight-medium);
    color: var(--fg-dim);
  }

  /* Vue active : remplie à l'accent. */
  .switcher button.active {
    background: var(--accent-bg);
    color: var(--accent-fg);
    font-weight: var(--weight-semibold);
    box-shadow: 0 1px 2px color-mix(in srgb, var(--accent-bg) 40%, transparent);
  }

  .short,
  .today-icon {
    display: none;
  }

  .sync.problem {
    color: var(--warning);
  }

  .sync.running :global(svg) {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .badge {
    padding: 2px 8px;
    border-radius: 999px;
    font-size: var(--text-xs);
    font-weight: var(--weight-semibold);
    background: var(--today-bg);
    color: var(--accent);
  }

  @container header (max-width: 1040px) {
    .full {
      display: none;
    }

    .short {
      display: inline;
    }

    .switcher button {
      padding-inline: 9px;
    }

    .search input {
      width: 162px;
    }

    .search input:focus,
    .search input:not(:placeholder-shown) {
      width: 180px;
    }
  }

  /* Fenêtre réduite : la recherche se replie en icône et s'ouvre au focus. */
  @container header (max-width: 800px) {
    /* Plus de centrage exact : le titre se raccourcit pour laisser la place. */
    .bar {
      display: flex;
      gap: 4px;
      padding-left: 4px;
    }

    .start {
      flex: 1;
    }

    .start,
    .end {
      gap: 2px;
    }

    .title {
      flex: 1;
    }

    .badge,
    .today-label {
      display: none;
    }

    .today-icon {
      display: inline-flex;
    }

    .nav .today {
      padding-inline: 6px;
      box-shadow: none;
      margin-right: 0;
    }

    .search input {
      width: 34px;
      padding-right: 0;
      color: transparent;
      background: transparent;
      cursor: pointer;
    }

    .search input::placeholder {
      color: transparent;
    }

    .search input:focus,
    .search input:not(:placeholder-shown) {
      width: 160px;
      color: inherit;
      background: var(--entry-bg);
      cursor: text;
    }
  }
</style>
