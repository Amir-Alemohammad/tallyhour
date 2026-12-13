<script lang="ts">
  let {
    checked = $bindable(false),
    label,
    compact = false,
    onchange,
  }: {
    checked?: boolean;
    label: string;
    compact?: boolean;
    onchange?: (checked: boolean) => void;
  } = $props();
</script>

<label class="toggle-row" class:compact>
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

<style>
  .compact {
    font-size: 13px;
    min-height: 32px;
  }
</style>
