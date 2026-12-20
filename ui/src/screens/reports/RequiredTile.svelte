<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Kpi from "../../components/Kpi.svelte";
  import TextField from "../../components/TextField.svelte";
  import { REPORTS_TEXT } from "../../constants/reports";
  import { KpiParts } from "../../services/KpiParts";
  import { ReportsCopy } from "../../services/ReportsCopy";
  import type { MonthOverrideStore } from "../../stores/MonthOverrideStore";
  import type { DurationKpi } from "../../types/generated/DurationKpi";
  import type { RequiredNote } from "../../types/generated/RequiredNote";

  let {
    kpi,
    note,
    overrides,
  }: { kpi: DurationKpi; note: RequiredNote; overrides: MonthOverrideStore } = $props();

  const errorStore = $derived(overrides.error);
  const message = $derived(
    $errorStore !== null && $errorStore.yearMonth === note.month ? $errorStore.message : null,
  );

  let editing = $state(false);
  let draft = $state("");

  // The editor belongs to one month: moving the period closes it and drops the draft.
  const noteMonth = $derived(note.month);
  $effect(() => {
    void noteMonth;
    editing = false;
  });

  function open() {
    draft = String(note.hours);
    editing = true;
  }

  async function save(month: string) {
    if (await overrides.setHours(month, draft)) editing = false;
  }

  async function useDefault(month: string) {
    if (await overrides.remove(month)) editing = false;
  }

  function saveOnEnter(event: KeyboardEvent, month: string) {
    if (event.key !== "Enter" || !(event.target instanceof HTMLInputElement)) return;
    draft = event.target.value;
    void save(month);
  }

  function cancel(month: string) {
    editing = false;
    overrides.clearError(month);
  }
</script>

<Kpi label={REPORTS_TEXT.kpiRequired} parts={KpiParts.duration(kpi)}>
  <div class="note">
    <span>{note.text}</span>
    {#if note.month !== null && note.month_label !== null}
      <button
        type="button"
        class="edit"
        aria-label={ReportsCopy.editRequired(note.month_label)}
        onclick={open}
      >
        {REPORTS_TEXT.edit}
      </button>
    {/if}
  </div>
  {#if editing && note.month !== null && note.month_label !== null}
    {@const month = note.month}
    <div class="editor" role="presentation" onkeydown={(event) => saveOnEnter(event, month)}>
      <TextField
        id="required-hours"
        label={ReportsCopy.requiredField(note.month_label)}
        labelHidden
        inputmode="numeric"
        width="72px"
        value={draft}
        error={message}
        onchange={(text) => (draft = text)}
      />
      <Button variant="primary" onclick={() => save(month)}>{REPORTS_TEXT.save}</Button>
      <Button onclick={() => cancel(month)}>{REPORTS_TEXT.cancel}</Button>
      {#if note.overridden}
        <Button onclick={() => useDefault(month)}>{REPORTS_TEXT.useDefault}</Button>
      {/if}
    </div>
  {/if}
</Kpi>

<style>
  .note {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
    margin-top: 6px;
  }
  .edit {
    background: none;
    border: 0;
    padding: 0;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }
  .edit:hover {
    text-decoration: underline;
  }
  .editor {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin-top: 8px;
  }
</style>
