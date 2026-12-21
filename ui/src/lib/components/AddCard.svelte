<script lang="ts">
  import PlaceIcon from "./PlaceIcon.svelte";

  // What stands on the tile that adds games: a cover still to come. A pane of
  // clear glass with a fine edge and a little light from above, so it reads as
  // a cover of its own on any art behind it, and a plus.
  let { active }: { active: boolean } = $props();
</script>

<span class="pane"></span>
<span class="plus"><PlaceIcon place="add" {active} /></span>

<style>
  .pane,
  .plus {
    position: absolute;
    inset: 0;
  }

  .pane {
    background: linear-gradient(165deg, rgb(255 255 255 / 0.13), rgb(255 255 255 / 0.03) 46%, rgb(255 255 255 / 0.05));
    outline: 0.14vh solid rgb(255 255 255 / 0.2);
    outline-offset: -0.14vh;
  }

  .plus {
    width: 34%;
    margin: auto;
  }
</style>
