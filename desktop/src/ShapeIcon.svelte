<script lang="ts">
  import type { Shape } from './types';
  export let shape: Shape | undefined;
  export let color = 'currentColor';
  export let hollow = false;
  export let outlineWidth = 0.12;
  export let size = 32;
</script>
<svg width={size} height={size} viewBox="-1.1 -1.1 2.2 2.2" aria-hidden="true">
  {#if shape}<path d={shape.path} transform="scale(1,-1)" fill={hollow ? 'none' : color} stroke={color} stroke-width={hollow ? outlineWidth : 0.12} stroke-linejoin="round"/>{/if}
</svg>
