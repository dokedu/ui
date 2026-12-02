<script setup lang="ts">
// The 16-unit grid our icons are drawn on, as faint graph paper behind the overview's center tile: one pattern with a
// hairline every unit and a stronger one every 4, so both share one origin. The origin sits on the tile's center,
// rounded to a whole pixel, and the lines on half pixels, so they stay 1px crisp. Fades out toward the edges.
const unit = 10
const major = unit * 4
const root = useTemplateRef("root")
const { width, height } = useElementSize(root)
const origin = computed(() => ({ x: Math.round(width.value / 2), y: Math.round(height.value / 2) }))
const minor = [1, 2, 3].map((step) => step * unit + 0.5)
</script>

<template>
  <div
    ref="root"
    class="text-neutral-strong mask-radial-from-15% mask-radial-to-75% mask-radial-at-center"
    aria-hidden="true"
  >
    <svg class="size-full" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <pattern
          id="k-icon-grid"
          :width="major"
          :height="major"
          patternUnits="userSpaceOnUse"
          :x="origin.x"
          :y="origin.y"
        >
          <g stroke="currentColor" fill="none" shape-rendering="crispEdges">
            <path :d="minor.map((at) => `M ${at} 0 V ${major} M 0 ${at} H ${major}`).join(' ')" stroke-opacity="0.05" />
            <path :d="`M 0.5 0 V ${major} M 0 0.5 H ${major}`" stroke-opacity="0.1" />
          </g>
        </pattern>
      </defs>
      <rect width="100%" height="100%" fill="url(#k-icon-grid)" />
    </svg>
  </div>
</template>
