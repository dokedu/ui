<script setup lang="ts">
// The app's main navigation column, usually in d-app-shell's #sidebar. Width comes from --sidebar-width (16rem by
// default):
//   <d-sidebar label="Main">
//     <d-sidebar-header><d-sidebar-workspace v-model="workspace" :options="workspaces" /></d-sidebar-header>
//     <d-sidebar-content>
//       <d-sidebar-group>
//         <d-sidebar-link to="/" exact><template #leading><d-icon-inbox /></template>Home</d-sidebar-link>
//       </d-sidebar-group>
//       <d-sidebar-group label="Workspace" collapsible>
//         <d-sidebar-link to="/members" :count="3">
//           <template #leading><d-icon-users /></template>
//           Members
//         </d-sidebar-link>
//       </d-sidebar-group>
//     </d-sidebar-content>
//     <d-sidebar-footer>...</d-sidebar-footer>
//   </d-sidebar>
const { label, bordered = false } = defineProps<{ label: string; bordered?: boolean }>()
</script>

<template>
  <nav
    data-theme-sidebar
    :aria-label="label"
    class="flex h-full w-(--sidebar-width,16rem) shrink-0 flex-col text-neutral-strong"
    :class="bordered && 'border-r border-neutral-subtle'"
  >
    <slot />
  </nav>
</template>
