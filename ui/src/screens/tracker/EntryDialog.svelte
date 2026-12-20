<script lang="ts">
  import { untrack } from "svelte";
  import Button from "../../components/Button.svelte";
  import Checkbox from "../../components/Checkbox.svelte";
  import DatePicker from "../../components/DatePicker.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import Picker from "../../components/Picker.svelte";
  import TimeField from "../../components/TimeField.svelte";
  import { DurationText } from "../../services/DurationText";
  import { EntryForm } from "../../services/EntryForm";
  import { TimeText } from "../../services/TimeText";
  import type { EntryFields } from "../../types/generated/EntryFields";
  import type { EntryView } from "../../types/generated/EntryView";
  import type { ProjectView } from "../../types/generated/ProjectView";
  import type { SpanInput } from "../../types/generated/SpanInput";
  import type { TagView } from "../../types/generated/TagView";
  import type { EntryFormState } from "../../types/tracker";

  let {
    entry,
    initial,
    projects,
    tags,
    onsave,
    ondelete,
    onclose,
  }: {
    entry: EntryView | null;
    initial: EntryFormState;
    projects: ProjectView[];
    tags: TagView[];
    onsave: (fields: EntryFields, span: SpanInput, spanChanged: boolean) => void;
    ondelete?: () => void;
    onclose: () => void;
  } = $props();

  // The form is a private working copy of `initial`; later prop changes must not reset it.
  let form = $state<EntryFormState>(untrack(() => ({ ...initial, tagIds: [...initial.tagIds] })));

  const spanChanged = $derived(EntryForm.spanChanged(form, entry));
  const minutes = $derived(TimeText.spanMinutes(form.from, form.to));
  const durationText = $derived(
    !spanChanged && entry
      ? entry.duration_label
      : minutes === null
        ? "–"
        : DurationText.hm(minutes),
  );
  const items = $derived(EntryForm.projectItems(projects, entry?.project_id ?? null));

  function save() {
    onsave(EntryForm.fields(form), EntryForm.span(form), spanChanged);
  }
</script>

<Dialog open title={entry ? "Edit time entry" : "Add time"} {onclose}>
  <div class="field">
    <label for="entry-description" class="lbl">Description</label>
    <input
      id="entry-description"
      placeholder="What did you work on?"
      bind:value={form.description}
    />
  </div>
  <div class="field">
    <span class="lbl">Project</span>
    <Picker
      {items}
      value={form.projectId}
      onpick={(id) => (form = EntryForm.withProject(form, id, projects))}
      ariaLabel="Project"
      fullWidth
    />
  </div>
  <div class="field">
    <span class="lbl">Tags</span>
    <div class="chips">
      {#each tags as tag (tag.id)}
        {@const on = form.tagIds.includes(tag.id)}
        <button
          type="button"
          class="btn chip"
          class:on
          aria-pressed={on}
          onclick={() => (form.tagIds = EntryForm.toggleTag(form.tagIds, tag.id))}
        >
          {tag.name}
        </button>
      {/each}
    </div>
  </div>
  <div class="span">
    <div class="field">
      <span class="lbl">Date</span>
      <DatePicker ariaLabel="Date" value={form.date} onpick={(date) => (form.date = date)} />
    </div>
    <div class="field">
      <label for="entry-from" class="lbl">From</label>
      <TimeField id="entry-from" ariaLabel="From" width="92px" bind:value={form.from} />
    </div>
    <div class="field">
      <label for="entry-to" class="lbl">To</label>
      <TimeField id="entry-to" ariaLabel="To" width="92px" bind:value={form.to} />
    </div>
    <span class="mono dur">{durationText}</span>
  </div>
  <Checkbox label="Billable" bind:checked={form.billable} />
  <div class="actions">
    <Button variant="primary" class="save" onclick={save}>Save</Button>
    <Button onclick={onclose}>Cancel</Button>
    {#if entry}
      <button type="button" class="btn destructive" onclick={ondelete}>Delete</button>
    {/if}
  </div>
</Dialog>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    min-height: 34px;
    font-size: 13px;
  }
  .chip.on,
  .chip.on:hover {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accentInk);
  }
  .chip.on:hover {
    background: var(--accentHover);
  }
  .span {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: flex-end;
  }
  .dur {
    font-size: 18px;
    font-weight: 600;
    min-height: 40px;
    display: inline-flex;
    align-items: center;
  }
  .actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }
  .actions :global(.save) {
    flex: 1;
  }
</style>
