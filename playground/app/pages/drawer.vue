<script setup lang="ts">
const sizes = ["sm", "md", "lg"] as const
const name = ref("Design team")
const open = ref(false)
</script>

<template>
  <k-page title="Drawer" description="A panel from the edge of the screen for details and longer forms.">
    <k-section>
      <d-drawer v-model:open="open">
        <d-drawer-trigger><d-button>Team settings</d-button></d-drawer-trigger>
        <d-drawer-content title="Team settings" description="Changes apply to everyone on the team.">
          <div class="flex flex-col gap-4">
            <d-field label="Name"><d-input v-model="name" /></d-field>
            <d-field label="Description" description="Shown on the team page."><d-input /></d-field>
          </div>
          <d-drawer-footer>
            <d-drawer-close><d-button>Cancel</d-button></d-drawer-close>
            <d-button variant="solid" @click="open = false">Save</d-button>
          </d-drawer-footer>
        </d-drawer-content>
      </d-drawer>
    </k-section>

    <k-section title="Sides">
      <d-drawer>
        <d-drawer-trigger><d-button>From the left</d-button></d-drawer-trigger>
        <d-drawer-content side="left" size="sm" title="Workspaces">
          <p class="text-neutral-subtle">Without a footer, the body runs to the bottom.</p>
        </d-drawer-content>
      </d-drawer>
    </k-section>

    <k-section title="Sizes">
      <d-drawer v-for="size in sizes" :key="size">
        <d-drawer-trigger
          ><d-button>{{ kitchenLabel(size) }}</d-button></d-drawer-trigger
        >
        <d-drawer-content :size="size" :title="kitchenLabel(size)">
          <p class="text-neutral-subtle">The panel shrinks to fit small screens.</p>
        </d-drawer-content>
      </d-drawer>
    </k-section>

    <k-section title="Flush">
      <d-drawer>
        <d-drawer-trigger><d-button>Navigation</d-button></d-drawer-trigger>
        <d-drawer-content side="left" size="sm" title="Navigation" flush>
          <d-sidebar label="Navigation" class="[--sidebar-width:100%]">
            <d-sidebar-content>
              <d-sidebar-group>
                <d-sidebar-link to="/drawer">
                  <template #leading><d-icon-inbox /></template>
                  Inbox
                </d-sidebar-link>
                <d-sidebar-link to="/list">
                  <template #leading><d-icon-users /></template>
                  Members
                </d-sidebar-link>
              </d-sidebar-group>
            </d-sidebar-content>
          </d-sidebar>
        </d-drawer-content>
      </d-drawer>
    </k-section>

    <k-section title="Long content">
      <d-drawer>
        <d-drawer-trigger><d-button>Activity</d-button></d-drawer-trigger>
        <d-drawer-content title="Activity" description="Everything that happened in the workspace this week.">
          <ul class="flex flex-col gap-3 text-neutral-subtle">
            <li v-for="n in 40" :key="n">Someone on the team updated file {{ n }}.</li>
          </ul>
          <d-drawer-footer>
            <template #leading><d-button variant="link">Export</d-button></template>
            <d-drawer-close><d-button>Close</d-button></d-drawer-close>
          </d-drawer-footer>
        </d-drawer-content>
      </d-drawer>
    </k-section>
  </k-page>
</template>
