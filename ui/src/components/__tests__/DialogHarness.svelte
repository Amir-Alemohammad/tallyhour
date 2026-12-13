<script lang="ts">
  import Dialog from "../Dialog.svelte";
  import Picker from "../Picker.svelte";

  let {
    open,
    title,
    onclose,
    withPicker = false,
    flush = false,
    closeDisabled = false,
  }: {
    open: boolean;
    title: string;
    onclose: () => void;
    withPicker?: boolean;
    flush?: boolean;
    closeDisabled?: boolean;
  } = $props();

  let picked = $state("a");
  const items = [
    { value: "a", label: "Alpha" },
    { value: "b", label: "Beta" },
  ];
</script>

<Dialog {open} {title} {onclose} {flush} {closeDisabled}>
  {#if withPicker}
    <Picker {items} value={picked} onpick={(v) => (picked = v)} ariaLabel="Project" />
  {:else}
    <input aria-label="Description" />
  {/if}
</Dialog>
