<script lang="ts">
import type { ViewKind } from "../dates";
import type { SyncStatus } from "../types";
import DateJump from "./DateJump.svelte";
import Icon from "./Icon.svelte";

interface Props {
  title: string;
  focus: Date;
  view: ViewKind;
  demo: boolean;
  sync: SyncStatus | null;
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
  { kind: "day", label: "Jour", key: "J" },
  { kind: "week", label: "Semaine", key: "S" },
  { kind: "month", label: "Mois", key: "M" },
  { kind: "agenda", label: "Agenda", key: "A" },
];

const timeFmt = new Intl.DateTimeFormat("fr-FR", { hour: "2-digit", minute: "2-digit" });
const syncLabel = $derived.by(() => {
  if (!sync) return "Synchroniser";
  if (sync.running) return "Synchronisation…";
  if (sync.errors.length > 0) return `Erreur de synchronisation : ${sync.errors.join(" ; ")}`;
  if (sync.last_success) return `Synchronisé à ${timeFmt.format(new Date(sync.last_success))}`;
  return "Synchroniser";
});
const syncProblem = $derived(!!sync && (sync.errors.length > 0 || sync.needs_reauth.length > 0));
</script>

<header>
  <div class="start">
    <button aria-label="Afficher ou masquer la barre latérale" class="icon-only" onclick={onToggleSidebar}><Icon name="sidebar" /></button>
    <button aria-label="Nouvel événement" title="Nouvel événement (N)" class="icon-only" onclick={onNew}><Icon name="add" /></button>
    <button onclick={onToday} title="Aujourd'hui (T)" aria-label="Aujourd'hui">
      <span class="today-label">Aujourd'hui</span><span class="today-icon"><Icon name="calendar" /></span>
    </button>
    <button aria-label="Période précédente" title="Période précédente (Page précédente)" class="icon-only" onclick={onPrevious}><Icon name="previous" /></button>
    <button aria-label="Période suivante" title="Période suivante (Page suivante)" class="icon-only" onclick={onNext}><Icon name="next" /></button>
  </div>
  <div class="center"><DateJump {title} {focus} {onPick} /></div>
  <div class="end">
    {#if demo}<span class="badge" title="Hors de Tauri : données fictives">Démo</span>{/if}
    <div class="switcher" role="radiogroup" aria-label="Vue">
      {#each views as v (v.kind)}
        <button
          role="radio"
          aria-checked={view === v.kind}
          class:active={view === v.kind}
          title="{v.label} ({v.key})"
          onclick={() => onView(v.kind)}
        >
          <span class="full">{v.label}</span><span class="short" aria-hidden="true">{v.key}</span>
        </button>
      {/each}
    </div>
    <button
      class="sync"
      class:running={sync?.running}
      class:problem={syncProblem}
      aria-label={syncLabel}
      title={syncLabel}
      disabled={sync?.running}
      onclick={onSync}
    >
      <Icon name="refresh" />
    </button>
  </div>
</header>

<style>
  header {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 8px;
    height: 48px;
    padding: 0 8px;
    background: var(--headerbar-bg);
    border-bottom: 1px solid var(--border);
  }

  .start,
  .end {
    display: flex;
    align-items: center;
    gap: 2px;
    min-width: 0;
  }

  .end {
    justify-self: end;
    gap: 6px;
  }

  .center {
    min-width: 0;
    display: flex;
    justify-content: center;
  }

  .switcher {
    display: flex;
    padding: 2px;
    border-radius: 8px;
    background: var(--hover);
  }

  .switcher button {
    padding: 4px 10px;
    font-size: 13px;
  }

  .switcher button.active {
    background: var(--view-bg);
    font-weight: 600;
    box-shadow: 0 1px 2px rgb(0 0 6 / 0.15);
  }

  .short,
  .today-icon {
    display: none;
  }

  .sync {
    font-size: 16px;
    line-height: 1;
  }

  .sync.problem {
    color: var(--warning);
  }

  .sync.running {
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
    font-size: 12px;
    font-weight: 600;
    background: var(--today-bg);
    color: var(--accent);
  }

  @media (max-width: 860px) {
    .full {
      display: none;
    }

    .short {
      display: inline;
    }
  }

  /* Téléphone ou fenêtre réduite : le titre prend la place restante. */
  @media (max-width: 560px) {
    header {
      grid-template-columns: auto minmax(0, 1fr) auto;
      gap: 4px;
      padding: 0 4px;
    }

    button,
    .switcher button {
      padding: 4px 6px;
    }

    .badge,
    .today-label {
      display: none;
    }

    .today-icon {
      display: inline-flex;
    }
  }
</style>
