<script lang="ts">
  import type { IconName } from "../constants/icons";
  import Icon from "./Icon.svelte";

  let {
    label,
    icon,
    size = "md",
    disabled = false,
    onclick,
  }: {
    label: string;
    icon: IconName;
    size?: "md" | "sm";
    disabled?: boolean;
    onclick?: (event: MouseEvent) => void;
  } = $props();
</script>

<button
  type="button"
  class="ib"
  class:sm={size === "sm"}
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
