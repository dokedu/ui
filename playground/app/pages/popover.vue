<script setup lang="ts">
const sides = ["top", "right", "bottom", "left"] as const
const email = ref("")
</script>

<template>
  <k-page title="Popover" description="A floating panel next to its trigger for small forms and details.">
    <k-section>
      <d-popover>
        <d-popover-trigger>
          <d-button>
            <template #leading><d-icon-users /></template>
            Invite
          </d-button>
        </d-popover-trigger>
        <d-popover-content class="w-72">
          <div class="flex flex-col gap-3">
            <d-field label="Email" description="They'll join the workspace as a member.">
              <d-input v-model="email" type="email" placeholder="name@example.com" />
            </d-field>
            <div class="flex justify-end gap-2">
              <d-popover-close><d-button size="sm">Cancel</d-button></d-popover-close>
              <d-popover-close><d-button size="sm" variant="solid">Send invite</d-button></d-popover-close>
            </div>
          </div>
        </d-popover-content>
      </d-popover>
    </k-section>

    <k-section title="Sides">
      <d-popover v-for="side in sides" :key="side">
        <d-popover-trigger
          ><d-button>{{ side }}</d-button></d-popover-trigger
        >
        <d-popover-content :side="side" align="center">
          <p class="text-neutral-subtle">Opens on the {{ side }}.</p>
        </d-popover-content>
      </d-popover>
    </k-section>

    <k-section title="Icon trigger">
      <d-popover>
        <d-popover-trigger>
          <d-button variant="ghost" aria-label="Workspace info">
            <template #leading><d-icon-globe /></template>
          </d-button>
        </d-popover-trigger>
        <d-popover-content align="end" class="w-64">
          <p class="font-medium text-neutral-strong">Public workspace</p>
          <p class="mt-1 text-neutral-subtle">Anyone with the link can view it.</p>
        </d-popover-content>
      </d-popover>
    </k-section>
  </k-page>
</template>
