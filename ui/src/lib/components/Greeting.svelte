<script lang="ts">
  // A line avalon says to the player ("welcome back", "see you soon", "starting
  // game"): our words in small letters, the player's name after them as it is,
  // all in one line of the same letters. Only the words: the screens bring
  // them in and out.
  let { line, name = null }: { line: string; name?: string | null } = $props();
</script>

<div class="greeting">
  <span class="words">{line}{#if name}, {name}{/if}</span>
</div>

<style>
  /* Light, wide letters; the padding balances the trailing letter spacing. */
  .words {
    display: block;
    padding-left: 0.26em;
    font-size: 3vh;
    font-weight: 300;
    letter-spacing: 0.26em;
    white-space: nowrap;
    color: var(--accent);
    text-shadow: 0 0.2vh 1vh rgb(0 0 0 / 0.6);
  }
</style>
