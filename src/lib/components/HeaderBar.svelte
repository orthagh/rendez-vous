<script lang="ts">
interface Props {
  year: number;
  month: number;
  demo: boolean;
  onPrevious: () => void;
  onNext: () => void;
  onToday: () => void;
  onToggleSidebar: () => void;
}

const { year, month, demo, onPrevious, onNext, onToday, onToggleSidebar }: Props = $props();

const title = $derived(
  new Intl.DateTimeFormat("fr-FR", { month: "long", year: "numeric" }).format(new Date(year, month - 1, 1)),
);
</script>

<header>
  <div class="start">
    <button aria-label="Afficher ou masquer la barre latérale" onclick={onToggleSidebar}>☰</button>
    <button onclick={onToday}>Aujourd'hui</button>
    <button aria-label="Mois précédent" onclick={onPrevious}>‹</button>
    <button aria-label="Mois suivant" onclick={onNext}>›</button>
  </div>
  <h1>{title}</h1>
  <div class="end">
    {#if demo}<span class="badge" title="Hors de Tauri : données fictives">Démo</span>{/if}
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

  .start {
    display: flex;
    gap: 2px;
  }

  .end {
    justify-self: end;
  }

  h1 {
    margin: 0;
    font-size: 15px;
    font-weight: 700;
    text-transform: capitalize;
  }

  .badge {
    padding: 2px 8px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 600;
    background: var(--today-bg);
    color: var(--accent);
  }
</style>
