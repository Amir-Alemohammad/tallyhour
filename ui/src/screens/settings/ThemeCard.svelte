<script lang="ts">
  import Card from "../../components/Card.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import { SETTINGS_TEXT, THEME_OPTIONS } from "../../constants/settings";
  import type { ThemeStore } from "../../stores/ThemeStore";

  let { theme }: { theme: ThemeStore } = $props();

  const choice = $derived(theme.choice);
</script>

<Card padding="20px 22px">
  <div class="stack">
    <h2 class="h head">{SETTINGS_TEXT.themeTitle}</h2>
    <Segmented
      options={THEME_OPTIONS}
      value={$choice}
      ariaLabel={SETTINGS_TEXT.themeTitle}
      onchange={(picked) => void theme.choose(picked)}
    />
  </div>
</Card>

<style>
  .stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .head {
    font-size: 17px;
  }
</style>
