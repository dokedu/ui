<script setup lang="ts">
const members = [
  { id: 1, name: "Alex Morgan", email: "alex@example.com", role: "Owner" },
  { id: 2, name: "Sam Lee", email: "sam@example.com", role: "Admin" },
  { id: 3, name: "Robin Park", email: "robin@example.com", role: "Member" },
]
const densities = ["comfortable", "compact", "menu"] as const
const separators = ["inset", "full", "none"] as const
const selected = ref(2)
</script>

<template>
  <k-page title="List" description="Rows of things with separators, density and a whole-row action.">
    <k-section>
      <d-list aria-label="Members" class="rounded-xl bg-layer-1 py-1">
        <d-list-items>
          <d-list-row v-for="member in members" :key="member.id">
            <d-list-text :title="member.name" :description="member.email" />
            <span class="text-neutral-subtle">{{ member.role }}</span>
          </d-list-row>
        </d-list-items>
      </d-list>
    </k-section>

    <k-section v-for="density in densities" :key="density" :title="kitchenLabel(density)">
      <d-list aria-label="Members" class="rounded-xl bg-layer-1 py-1">
        <d-list-items :density="density">
          <d-list-row v-for="member in members" :key="member.id">
            <d-list-text :title="member.name" :description="member.email" />
            <span class="text-neutral-subtle">{{ member.role }}</span>
          </d-list-row>
        </d-list-items>
      </d-list>
    </k-section>

    <k-section v-for="separator in separators" :key="separator" :title="kitchenLabel(separator)">
      <d-list aria-label="Members" class="rounded-xl bg-layer-1 py-1">
        <d-list-items :separator="separator">
          <d-list-row v-for="member in members" :key="member.id">
            <d-list-text :title="member.name" />
          </d-list-row>
        </d-list-items>
      </d-list>
    </k-section>

    <k-section title="Cells and a row action">
      <d-list aria-label="Members" class="rounded-xl bg-layer-1 py-1">
        <d-list-items>
          <d-list-row v-for="member in members" :key="member.id" :selected="selected === member.id">
            <d-list-cell grow>
              <template #action>
                <d-list-primary-action :aria-label="member.name" @click="selected = member.id" />
              </template>
              <d-list-text :title="member.name" :description="member.email" />
            </d-list-cell>
            <d-list-cell align="right">
              <d-button size="sm" variant="ghost" aria-label="More">
                <template #leading><d-icon-more-horizontal /></template>
              </d-button>
            </d-list-cell>
          </d-list-row>
        </d-list-items>
      </d-list>
    </k-section>

    <k-section title="Links as rows">
      <d-list aria-label="Pages" class="rounded-xl bg-layer-1 py-1">
        <d-list-items density="compact">
          <d-list-row v-for="page in ['button', 'input', 'dropdown']" :key="page">
            <d-list-cell grow>
              <template #action><d-list-primary-action :to="`/${page}`" :aria-label="page" /></template>
              <d-list-text :title="page" class="capitalize" />
            </d-list-cell>
            <d-list-cell align="right"><d-chevron-right class="size-4 text-neutral-weak" /></d-list-cell>
          </d-list-row>
        </d-list-items>
      </d-list>
    </k-section>

    <k-section title="Empty">
      <d-list aria-label="Invites" class="rounded-xl bg-layer-1">
        <d-list-status>
          <d-empty-state title="No open invites" description="People you invite show up here.">
            <template #icon><d-icon-mail /></template>
            <template #actions><d-button>Invite people</d-button></template>
          </d-empty-state>
        </d-list-status>
      </d-list>
    </k-section>

    <k-section title="Loading">
      <d-list aria-label="Invites" class="rounded-xl bg-layer-1">
        <d-list-status>Loading invites…</d-list-status>
      </d-list>
    </k-section>
  </k-page>
</template>
