<script lang="ts">
  import { ICONS, type IconName } from "../constants/icons";

  let { name, size = 16 }: { name: IconName; size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="2"
  aria-hidden="true"
>
  <!-- eslint-disable-next-line svelte/no-at-html-tags -- static markup from ICONS, never user input -->
  {@html ICONS[name]}
</svg>
