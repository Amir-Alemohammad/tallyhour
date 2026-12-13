<script lang="ts">
  import { EntryForm } from "../../services/EntryForm";
  import type { CatalogStore } from "../../stores/CatalogStore";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import EntryDialog from "./EntryDialog.svelte";

  let { tracker, catalog }: { tracker: TrackerStore; catalog: CatalogStore } = $props();

  const editing = $derived(tracker.editing);
  const adding = $derived(tracker.adding);
  const projects = $derived(catalog.projects);
  const tags = $derived(catalog.tags);
</script>

{#if $editing}
  {@const entry = $editing}
  <EntryDialog
    {entry}
    initial={EntryForm.fromEntry(entry)}
    projects={$projects}
    tags={$tags}
    onsave={(fields, span, spanChanged) =>
      void tracker.saveEdit(entry.id, fields, span, spanChanged)}
    ondelete={() => void tracker.deleteEntry(entry)}
    onclose={() => tracker.closeEdit()}
  />
{:else if $adding}
  <EntryDialog
    entry={null}
    initial={$adding}
    projects={$projects}
    tags={$tags}
    onsave={(fields, span, spanChanged) => void tracker.saveEdit(null, fields, span, spanChanged)}
    ondelete={() => {}}
    onclose={() => tracker.closeEdit()}
  />
{/if}
