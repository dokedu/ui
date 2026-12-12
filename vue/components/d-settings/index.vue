<script setup lang="ts">
// The column of a settings page: d-settings-header first, then groups and sections, all with the same rhythm.
// Groups that follow each other sit close, a titled section gets room on both sides. `readable` caps the width.
//   <d-settings readable>
//     <d-settings-header title="General" description="How the workspace looks to its members." />
//     <d-settings-section title="Workspace">
//       <d-settings-group>
//         <d-settings-row title="Name"><template #control><d-input v-model="name" /></template></d-settings-row>
//       </d-settings-group>
//     </d-settings-section>
//   </d-settings>
const { readable = false } = defineProps<{ readable?: boolean }>()
</script>

<template>
  <div
    data-slot="settings"
    class="flex w-full min-w-0 flex-col gap-4 [&>[data-slot=settings-header]+*]:mt-4! [&>[data-slot=settings-section]:not(:first-child)]:mt-8 [&>[data-slot=settings-section]+*]:mt-8"
    :class="readable && 'mx-auto max-w-2xl'"
  >
    <slot />
  </div>
</template>
