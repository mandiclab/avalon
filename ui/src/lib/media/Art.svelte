<script lang="ts">
  // The picture of a film or a series over the whole of what it stands in,
  // darker where the words are: on its page, behind the shelves, or behind a
  // wall of cards.
  let { src, behind }: { src: string; behind: "page" | "shelves" | "wall" } = $props();
</script>

<div class="art {behind}"><img {src} alt="" /></div>

<style>
  .art {
    position: absolute;
    inset: 0;
    background: #070911;
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 20%;
  }

  .art::after {
    content: "";
    position: absolute;
    inset: 0;
  }

  .page::after {
    background:
      linear-gradient(to right, rgb(5 7 14 / 0.95) 15%, rgb(5 7 14 / 0.45) 65%, rgb(5 7 14 / 0.25)),
      linear-gradient(to top, rgb(5 7 14 / 0.9), transparent 50%);
  }

  /* Words on the left, the cards along the foot, the name of the screen on top. */
  .shelves::after {
    background:
      linear-gradient(to right, rgb(5 7 14 / 0.88) 10%, rgb(5 7 14 / 0.5) 55%, rgb(5 7 14 / 0.12) 90%),
      linear-gradient(to top, rgb(5 7 14 / 0.92) 12%, rgb(5 7 14 / 0.55) 48%, transparent 75%),
      linear-gradient(rgb(5 7 14 / 0.6), transparent 22%);
  }

  /* Cards everywhere: it is only felt. */
  .wall::after {
    background: linear-gradient(rgb(5 7 14 / 0.72), rgb(5 7 14 / 0.88) 45%);
  }
</style>
