<script lang="ts">
  // What goes from edge to edge: avalon's name. Anything can stand here instead,
  // drawn in `currentColor` and reaching to the very edges of its box, for that
  // box is what touches the edges of the screen.
</script>

<span>avalon</span>

<style>
  span {
    display: block;
    /* No room over the letters or under them, nor after the last one. */
    padding-top: 0.045em;
    margin-right: -0.3em;
    font-size: 7.4vh;
    font-weight: 350;
    letter-spacing: 0.3em;
    line-height: 1;
    white-space: nowrap;
    text-box: trim-both cap alphabetic;
  }
</style>
