<script lang="ts">
  // "This is on Home": a solid house of two sides, the left one in the light and
  // the right one in shade, as on avalon's own icon. In the corner of a cover
  // (Badge) and beside the name of a pinned shelf. The Home tile keeps its line.
  // Not `on`, its right side is folded away behind the left one.
  let { on = true }: { on?: boolean } = $props();
</script>

<svg class:on viewBox="0 0 24 24" aria-hidden="true">
  <!-- It reaches a little under the left side, so no seam shows between them. -->
  <path class="shade" d="M12 1.2L22.4 11V22.4H15.8V15.6L12 12L11.6 12.4V1.6z" />
  <path d="M12 1.2V12L8.2 15.6V22.4H1.6V11z" />
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: 100%;
    fill: var(--accent);
  }

  .shade {
    fill: #a3aecf;
    transform: scaleX(0);
    transform-origin: 12px 0;
    transform-box: view-box;
    transition: transform 220ms var(--ease-in-out);
  }

  .on .shade {
    transform: none;
    transition: transform var(--motion-glide) var(--ease-out) 160ms;
  }
</style>
