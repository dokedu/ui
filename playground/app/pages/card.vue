<template>
  <k-page title="Card" description="A raised box that groups related content.">
    <k-section>
      <d-card class="w-full">The workspace has 12 members across 3 teams.</d-card>
    </k-section>

    <k-section title="Header, actions and footer">
      <d-card class="w-full" title="Members" description="People who can access this workspace.">
        <template #actions>
          <d-button size="sm">
            <template #leading><d-icon-plus /></template>
            Invite
          </d-button>
        </template>
        <p class="text-neutral-subtle">Invite people by email or share a link.</p>
        <template #footer>
          <d-button>Cancel</d-button>
          <d-button variant="solid">Save</d-button>
        </template>
      </d-card>
    </k-section>

    <k-section title="Flush">
      <d-card class="w-full" title="Teams" flush>
        <ul class="divide-y divide-neutral-subtle">
          <li v-for="team in ['Design', 'Engineering', 'Support']" :key="team" class="px-4 py-2.5">{{ team }}</li>
        </ul>
      </d-card>
    </k-section>
  </k-page>
</template>
