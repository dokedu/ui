<script setup lang="ts">
// Rows of things (members, files, sessions) with separators, density and a whole-row action:
//   <d-list aria-label="Members">
//     <d-list-items>
//       <d-list-row v-for="member in members" :key="member.id">
//         <d-list-cell grow>
//           <template #action><d-list-primary-action :to="member.url" :aria-label="member.name" /></template>
//           <d-list-text :title="member.name" :description="member.email" />
//         </d-list-cell>
//         <d-list-cell align="right"><d-button size="sm">Remove</d-button></d-list-cell>
//       </d-list-row>
//     </d-list-items>
//     <d-list-status v-if="!members.length">
//       <d-empty-state title="No members yet" description="Invite people to the team.">
//         <template #icon><d-icon-users /></template>
//       </d-empty-state>
//     </d-list-status>
//   </d-list>
</script>

<template>
  <div data-slot="list" role="group" class="@container/list flex w-full min-w-0 flex-col"><slot /></div>
</template>
