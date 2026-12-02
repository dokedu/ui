<script setup lang="ts">
const left = ref(240)
const right = ref(240)
const bottom = ref(160)
</script>

<template>
  <k-page title="Resize handle" description="Drag a panel's edge to resize it.">
    <k-section frame="sm">
      <div class="flex min-w-0 flex-1 bg-layer-1">
        <div id="resize-left" class="relative shrink-0 border-r border-neutral-subtle" :style="{ width: `${left}px` }">
          <d-resize-handle v-model="left" controls="resize-left" label="Left panel" :min="120" :max="480" />
        </div>
      </div>
    </k-section>

    <k-section title="Bottom panel" frame="sm">
      <div class="flex min-w-0 flex-1 flex-col justify-end bg-layer-1">
        <div
          id="resize-bottom"
          class="relative shrink-0 border-t border-neutral-subtle"
          :style="{ height: `${bottom}px` }"
        >
          <d-resize-handle
            v-model="bottom"
            edge="top"
            controls="resize-bottom"
            label="Bottom panel"
            :min="64"
            :max="320"
          />
        </div>
      </div>
    </k-section>

    <k-section title="Right panel" frame="sm">
      <div class="flex min-w-0 flex-1 justify-end bg-layer-1">
        <div
          id="resize-right"
          class="relative shrink-0 border-l border-neutral-subtle"
          :style="{ width: `${right}px` }"
        >
          <d-resize-handle
            v-model="right"
            edge="left"
            controls="resize-right"
            label="Right panel"
            :min="120"
            :max="480"
          />
        </div>
      </div>
    </k-section>
  </k-page>
</template>
