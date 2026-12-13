<script lang="ts">
  let {
    checked = $bindable(false),
    label,
    disabled = false,
    onchange,
  }: {
    checked?: boolean;
    label: string;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  } = $props();
</script>

<label class="toggle-row" class:disabled>
  <input type="checkbox" class="cb" {disabled} bind:checked onchange={() => onchange?.(checked)} />
  <span>{label}</span>
</label>

<style>
  .disabled {
    opacity: 0.6;
  }
</style>
