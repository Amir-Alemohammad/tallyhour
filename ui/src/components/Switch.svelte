<script lang="ts">
  let {
    checked = $bindable(false),
    label,
    onchange,
  }: { checked?: boolean; label: string; onchange?: (checked: boolean) => void } = $props();
</script>

<label class="toggle-row">
  <input
    type="checkbox"
    class="sw"
    role="switch"
    aria-checked={checked}
    bind:checked
    onchange={() => onchange?.(checked)}
  />
  <span>{label}</span>
</label>
