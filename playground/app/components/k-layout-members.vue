<script setup lang="ts">
// The members view: a list beside a detail panel, each scrolling on its own
const names = ["Alex Morgan", "Sam Lee", "Robin Park", "Jordan Diaz", "Taylor Kim", "Casey Brooks", "Morgan Reed"]
const roles = ["Owner", "Admin", "Member", "Member", "Guest"]
const teamNames = ["Design", "Engineering", "Operations"]
const members = Array.from({ length: 28 }, (_, index) => {
  const name = names[index % names.length]!
  return {
    id: index,
    name: index < names.length ? name : `${name} ${Math.floor(index / names.length) + 1}`,
    email: `${name.split(" ")[0]!.toLowerCase()}${index}@example.com`,
    role: roles[index % roles.length]!,
    team: teamNames[index % teamNames.length]!,
  }
})
const selectedId = ref(1)
const selected = computed(() => members.find((member) => member.id === selectedId.value) ?? members[0]!)
const role = ref("member")
watch(selected, (member) => (role.value = member.role.toLowerCase()), { immediate: true })
const search = ref("")
const visible = computed(() =>
  members.filter((member) => member.name.toLowerCase().includes(search.value.toLowerCase())),
)
const toast = useToast()
</script>

<template>
  <d-content-shell title="Members">
    <template #actions>
      <d-button variant="solid" @click="toast.toast({ title: 'Invite people' })">
        <template #leading><d-icon-user-plus /></template>
        Invite
      </d-button>
    </template>
    <template #toolbar>
      <div class="w-56">
        <d-input v-model="search" size="sm" placeholder="Search members…" aria-label="Search members">
          <template #leading><d-icon-search class="size-4" /></template>
        </d-input>
      </div>
      <span class="ml-auto px-2 text-neutral-subtle tabular-nums">{{ visible.length }} members</span>
    </template>
    <d-list aria-label="Members" class="p-1">
      <d-list-items density="compact">
        <d-list-row v-for="member in visible" :key="member.id" :selected="member.id === selectedId">
          <d-list-cell grow>
            <template #action>
              <d-list-primary-action :aria-label="member.name" @click="selectedId = member.id" />
            </template>
            <div class="flex min-w-0 flex-1 items-center gap-3">
              <d-avatar :name="member.name" size="sm" />
              <d-list-text :title="member.name" />
            </div>
          </d-list-cell>
          <d-list-cell align="right">
            <span class="text-neutral-subtle">{{ member.role }}</span>
          </d-list-cell>
        </d-list-row>
      </d-list-items>
    </d-list>
    <template #aside>
      <div class="flex flex-col gap-6 p-5">
        <div class="flex items-center gap-3">
          <d-avatar :name="selected.name" size="lg" />
          <div class="flex min-w-0 flex-col">
            <span class="truncate font-medium text-neutral-strong">{{ selected.name }}</span>
            <span class="truncate text-neutral-subtle">{{ selected.email }}</span>
          </div>
        </div>
        <d-field label="Role">
          <d-select
            v-model="role"
            :options="[
              { value: 'owner', label: 'Owner' },
              { value: 'admin', label: 'Admin' },
              { value: 'member', label: 'Member' },
              { value: 'guest', label: 'Guest' },
            ]"
          />
        </d-field>
        <div class="flex flex-col gap-2">
          <span class="text-neutral-strong">Team</span>
          <div>
            <d-badge>{{ selected.team }}</d-badge>
          </div>
        </div>
        <div class="flex flex-col gap-3">
          <span class="text-neutral-strong">Activity</span>
          <ul class="flex flex-col gap-3 text-neutral-subtle">
            <li v-for="day in 12" :key="day" class="flex justify-between gap-3">
              <span class="truncate">{{ day % 2 ? "Signed in" : "Updated a document" }}</span>
              <span class="shrink-0 tabular-nums">{{ day }} Oct</span>
            </li>
          </ul>
        </div>
        <d-button tone="danger" @click="toast.toast({ title: 'Remove from workspace' })">
          Remove from workspace
        </d-button>
      </div>
    </template>
  </d-content-shell>
</template>
