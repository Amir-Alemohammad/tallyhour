<script lang="ts">
  import type { IconName } from "../constants/icons";
  import Icon from "./Icon.svelte";

  let {
    label,
    icon,
    size = "md",
    tone = "neutral",
    disabled = false,
    onclick,
  }: {
    label: string;
    icon: IconName;
    size?: "md" | "sm";
    /** `destructive` turns the hover state red, for delete and discard. */
    tone?: "neutral" | "destructive";
    disabled?: boolean;
    onclick?: (event: MouseEvent) => void;
  } = $props();
</script>

<button
  type="button"
  class="ib"
  class:sm={size === "sm"}
  class:destructive={tone === "destructive"}
  aria-label={label}
  title={label}
  {disabled}
  {onclick}
>
  <Icon name={icon} size={size === "sm" ? 15 : 16} />
</button>

<style>
  .sm {
    width: 32px;
    height: 32px;
  }
</style>
