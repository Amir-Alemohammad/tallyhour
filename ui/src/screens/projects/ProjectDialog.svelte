<script lang="ts">
  import { untrack } from "svelte";
  import Button from "../../components/Button.svelte";
  import Checkbox from "../../components/Checkbox.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { PROJECTS_COPY } from "../../constants/projects";
  import TextField from "../../components/TextField.svelte";
  import type { ProjectDraftState } from "../../types/projects";
  import ColorSwatches from "./ColorSwatches.svelte";

  let {
    draft,
    palette,
    onsave,
    onclose,
  }: {
    draft: ProjectDraftState;
    palette: string[];
    onsave: (draft: ProjectDraftState) => Promise<string | null>;
    onclose: () => void;
  } = $props();

  // The form is a private working copy of `draft`; later prop changes must not reset it.
  let form = $state<ProjectDraftState>(untrack(() => ({ ...draft })));
  let message = $state<string | null>(null);
  let saving = $state(false);

  async function save() {
    saving = true;
    try {
      message = await onsave({ ...form });
    } finally {
      saving = false;
    }
    if (message === null) onclose();
  }
</script>

<Dialog
  open
  title={form.id === null ? PROJECTS_COPY.newProjectTitle : PROJECTS_COPY.editProjectTitle}
  maxWidth="500px"
  {onclose}
>
  <TextField
    id="project-name"
    label="Name"
    placeholder="Project name"
    value={form.name}
    onchange={(name) => (form.name = name)}
  />
  <div class="field">
    <span class="lbl">Color</span>
    <ColorSwatches colors={palette} value={form.color} onpick={(color) => (form.color = color)} />
  </div>
  <div class="row">
    <TextField
      id="project-estimate"
      label="Estimate (hours, 0 = none)"
      inputmode="numeric"
      width="160px"
      mono
      value={form.estimate}
      onchange={(estimate) => (form.estimate = estimate)}
    />
    <div class="billable">
      <Checkbox label="Billable by default" bind:checked={form.billable_default} />
    </div>
  </div>
  {#if message}
    <p class="err" role="alert">{message}</p>
  {/if}
  <div class="actions">
    <Button variant="primary" class="save" disabled={saving} onclick={save}>Save project</Button>
    <Button onclick={onclose}>Cancel</Button>
  </div>
</Dialog>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    align-items: flex-end;
  }
  .billable {
    display: flex;
    align-items: center;
    min-height: 40px;
  }
  .err {
    margin: 0;
    color: var(--danger);
    font-size: 13px;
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
