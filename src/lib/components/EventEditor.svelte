<script lang="ts">
import { untrack } from "svelte";
import { type EventForm, formError, moveStart } from "../editor";
import { _, pgettext } from "../i18n";
import type { Calendar } from "../types";

interface Props {
  initial: EventForm;
  mode: "create" | "edit";
  /** Agendas où l'on peut écrire. */
  calendars: Calendar[];
  /** Occurrence d'une répétition : seule elle sera modifiée. */
  recurring?: boolean;
  /** Description HTML venue de Google : non modifiable ici. */
  richDescription?: boolean;
  onSave: (form: EventForm) => Promise<void>;
  onDelete?: (() => Promise<void>) | undefined;
  onClose: () => void;
}

const {
  initial,
  mode,
  calendars,
  recurring = false,
  richDescription = false,
  onSave,
  onDelete,
  onClose,
}: Props = $props();

// Copie de travail : le brouillon initial ne change pas tant que l'éditeur est ouvert.
let form = $state<EventForm>(untrack(() => ({ ...initial })));
let busy = $state(false);
let error = $state<string | null>(null);
let confirmDelete = $state(false);
let dialog: HTMLDialogElement | undefined = $state();

const invalid = $derived(formError(form));
const color = $derived(calendars.find((c) => c.id === form.calendar_id)?.color ?? "var(--accent)");

$effect(() => {
  dialog?.showModal();
});

async function run(action: () => Promise<void>) {
  busy = true;
  error = null;
  try {
    await action();
    dialog?.close();
  } catch (e) {
    error = String(e);
  } finally {
    busy = false;
  }
}

function submit(e: SubmitEvent) {
  e.preventDefault();
  if (invalid || busy) return;
  run(() => onSave($state.snapshot(form)));
}
</script>

<dialog bind:this={dialog} onclose={onClose} aria-labelledby="editor-title" style:--cal-color={color}>
  <form onsubmit={submit}>
    <header>
      <button type="button" onclick={() => dialog?.close()}>{_("Annuler")}</button>
      <h2 id="editor-title">{mode === "create" ? _("Nouvel événement") : _("Modifier l'événement")}</h2>
      <button type="submit" class="pill" disabled={!!invalid || busy}>
        {mode === "create" ? _("Créer") : _("Enregistrer")}
      </button>
    </header>

    <div class="fields">
      <!-- svelte-ignore a11y_autofocus -->
      <input class="title" placeholder={_("Titre")} aria-label={_("Titre")} bind:value={form.title} autofocus />

      <label class="row">
        <span>{pgettext("champ", "Agenda")}</span>
        <span class="calendar">
          <span class="swatch" aria-hidden="true"></span>
          <select bind:value={form.calendar_id} disabled={mode === "edit"}>
            {#each calendars as cal (cal.id)}
              <option value={cal.id}>{cal.name}</option>
            {/each}
          </select>
        </span>
      </label>

      <label class="row switch">
        <span>{_("Journée entière")}</span>
        <input type="checkbox" role="switch" bind:checked={form.allDay} />
      </label>

      <div class="row">
        <span id="start-label">{form.allDay ? _("Premier jour") : _("Début")}</span>
        <span class="when" role="group" aria-labelledby="start-label">
          <input
            type="date"
            aria-label={_("Date de début")}
            value={form.startDate}
            onchange={(e) => (form = moveStart(form, e.currentTarget.value, form.startTime))}
          />
          {#if !form.allDay}
            <input
              type="time"
              aria-label={_("Heure de début")}
              step="300"
              value={form.startTime}
              onchange={(e) => (form = moveStart(form, form.startDate, e.currentTarget.value))}
            />
          {/if}
        </span>
      </div>

      <div class="row">
        <span id="end-label">{form.allDay ? _("Dernier jour") : pgettext("horaire", "Fin")}</span>
        <span class="when" role="group" aria-labelledby="end-label">
          <input type="date" aria-label={_("Date de fin")} bind:value={form.endDate} />
          {#if !form.allDay}
            <input type="time" aria-label={_("Heure de fin")} step="300" bind:value={form.endTime} />
          {/if}
        </span>
      </div>

      <input placeholder={_("Lieu")} aria-label={_("Lieu")} bind:value={form.location} />

      {#if richDescription}
        <p class="note">{_("La description contient une mise en forme : modifie-la dans Google Agenda.")}</p>
      {:else}
        <textarea placeholder={_("Description")} aria-label={_("Description")} rows="4" bind:value={form.description}></textarea>
      {/if}

      {#if mode === "create"}
        <label class="row switch">
          <span>{_("Ajouter une visio Google Meet")}</span>
          <input type="checkbox" role="switch" bind:checked={form.meet} />
        </label>
      {/if}

      {#if recurring}
        <p class="note">{_("Événement répété : seule cette occurrence sera modifiée.")}</p>
      {/if}
      {#if invalid && form.title !== ""}
        <p class="note warn">{invalid}</p>
      {/if}
      {#if error}
        <p class="note error" role="alert">{error}</p>
      {/if}
    </div>

    {#if onDelete}
      <footer>
        {#if confirmDelete}
          <span>{recurring ? _("Supprimer cette occurrence ?") : _("Supprimer l'événement ?")}</span>
          <button type="button" onclick={() => (confirmDelete = false)}>{_("Non")}</button>
          <button type="button" class="destructive" disabled={busy} onclick={() => onDelete && run(onDelete)}>
            {_("Supprimer")}
          </button>
        {:else}
          <button type="button" class="destructive-flat" onclick={() => (confirmDelete = true)}>
            {_("Supprimer l'événement")}
          </button>
        {/if}
      </footer>
    {/if}
  </form>
</dialog>

<style>
  dialog {
    width: min(440px, calc(100vw - 24px));
    max-height: calc(100vh - 24px);
    padding: 0;
    border: none;
    border-radius: var(--radius-l);
    background: var(--dialog-bg);
    color: var(--fg);
    box-shadow: var(--shadow-dialog);
  }

  dialog::backdrop {
    background: var(--backdrop);
  }

  header {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 8px;
    padding: 10px;
  }

  header > :last-child {
    justify-self: end;
  }

  header > :first-child {
    justify-self: start;
  }

  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 700;
  }

  .fields {
    display: grid;
    gap: 10px;
    padding: 4px 16px 16px;
  }

  input:not([type="checkbox"]),
  select,
  textarea {
    font: inherit;
    color: inherit;
    padding: 7px 10px;
    border: none;
    border-radius: 8px;
    background: var(--entry-bg);
    color-scheme: inherit;
  }

  input:focus-visible,
  select:focus-visible,
  textarea:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  textarea {
    resize: vertical;
  }

  input.title {
    font-size: 17px;
    font-weight: 600;
    border-left: 4px solid var(--cal-color);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 36px;
  }

  .calendar,
  .when {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .swatch {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--cal-color);
  }

  .switch input {
    appearance: none;
    position: relative;
    width: 42px;
    height: 24px;
    margin: 0;
    border-radius: 999px;
    background: var(--switch-off);
    cursor: pointer;
    transition: background 150ms;
  }

  .switch input::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.3);
    transition: translate 150ms;
  }

  .switch input:checked {
    background: var(--accent-bg);
  }

  .switch input:checked::after {
    translate: 18px 0;
  }

  .note {
    margin: 0;
    font-size: 13px;
    color: var(--fg-dim);
  }

  .warn {
    color: var(--warning);
  }

  .error {
    color: var(--error);
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 10px 16px 16px;
    border-top: 1px solid var(--border);
  }

  .destructive {
    background: var(--error);
    color: #fff;
    font-weight: 600;
  }

  .destructive-flat {
    color: var(--error);
    font-weight: 600;
  }
</style>
