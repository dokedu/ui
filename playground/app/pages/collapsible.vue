<script setup lang="ts">
const open = ref(false)
</script>

<template>
  <k-page title="Collapsible" description="One section that shows and hides.">
    <k-section>
      <d-collapsible v-model:open="open" class="flex w-full max-w-md flex-col gap-2">
        <d-collapsible-trigger>
          <d-button variant="ghost" class="self-start">
            Advanced settings
            <template #trailing>
              <d-chevron-down class="transition-transform duration-200" :class="open && 'rotate-180'" />
            </template>
          </d-button>
        </d-collapsible-trigger>
        <d-collapsible-content>
          <div class="flex flex-col gap-2 rounded-lg bg-layer-1 p-3 text-neutral-subtle">
            <p>Custom domain, data retention and audit logs for the organization.</p>
            <d-input placeholder="workspace.example.com" />
          </div>
        </d-collapsible-content>
      </d-collapsible>
    </k-section>

    <k-section title="Disabled">
      <d-collapsible disabled class="flex w-full max-w-md flex-col gap-2">
        <d-collapsible-trigger>
          <d-button variant="ghost" disabled class="self-start">
            Advanced settings
            <template #trailing><d-chevron-down /></template>
          </d-button>
        </d-collapsible-trigger>
        <d-collapsible-content>Custom domain, data retention and audit logs.</d-collapsible-content>
      </d-collapsible>
    </k-section>
  </k-page>
</template>
