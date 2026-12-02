<script setup lang="ts">
// The inbox view: a breadcrumb for team views, a toolbar with filters and a long list
const view = defineModel<LayoutView>("view", { default: "inbox" })
const team = computed(() => layoutTeams[view.value])

const filter = ref("all")
const search = ref("")
const people = ["Alex Morgan", "Sam Lee", "Robin Park", "Jordan Diaz", "Taylor Kim", "Casey Brooks"]
const subjects = [
  "Quarterly planning",
  "Access to the shared drive",
  "Team offsite dates",
  "New member onboarding",
  "Budget review",
  "Roadmap feedback",
  "Office move",
  "Weekly sync notes",
]
const messages = Array.from({ length: 32 }, (_, index) => ({
  id: index,
  from: people[index % people.length]!,
  subject: subjects[index % subjects.length]!,
  preview: "Here are the details we talked about, plus a few open questions for the team.",
  time: index < 4 ? `${9 + index}:${index % 2 ? "30" : "05"}` : `${(index % 27) + 1} Oct`,
  unread: index % 3 === 0,
}))
const visible = computed(() =>
  messages.filter(
    (message) =>
      (filter.value !== "unread" || message.unread) &&
      `${message.from} ${message.subject}`.toLowerCase().includes(search.value.toLowerCase()),
  ),
)
const toast = useToast()
</script>

<template>
  <d-content-shell :title="view === 'notifications' ? 'Notifications' : 'Inbox'">
    <template v-if="team" #title>
      <d-breadcrumb>
        <d-breadcrumb-item @click="view = 'inbox'">Teams</d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-item current>{{ team }}</d-breadcrumb-item>
      </d-breadcrumb>
    </template>
    <template #actions>
      <d-button variant="solid" @click="toast.toast({ title: 'New message' })">
        <template #leading><d-icon-pen-line /></template>
        New message
      </d-button>
    </template>
    <template #toolbar>
      <d-segmented v-model="filter" size="sm" aria-label="Filter">
        <d-segmented-item value="all">All</d-segmented-item>
        <d-segmented-item value="unread">Unread</d-segmented-item>
        <d-segmented-item value="assigned">Assigned</d-segmented-item>
      </d-segmented>
      <div class="ml-auto flex items-center gap-2">
        <div class="w-44">
          <d-input v-model="search" size="sm" placeholder="Search…" aria-label="Search messages">
            <template #leading><d-icon-search class="size-4" /></template>
          </d-input>
        </div>
        <d-button size="sm" variant="ghost" aria-label="Filters">
          <template #leading><d-icon-filter /></template>
        </d-button>
      </div>
    </template>
    <d-list aria-label="Messages" class="p-1">
      <d-list-items density="compact">
        <d-list-row v-for="message in visible" :key="message.id">
          <d-list-cell grow>
            <template #action>
              <d-list-primary-action :aria-label="message.subject" @click="toast.toast({ title: message.subject })" />
            </template>
            <div class="flex min-w-0 flex-1 items-center gap-3">
              <span
                aria-hidden="true"
                class="size-1.5 shrink-0 rounded-full"
                :class="message.unread ? 'bg-accent' : 'bg-transparent'"
              />
              <d-avatar :name="message.from" size="sm" />
              <span class="w-32 shrink-0 truncate" :class="message.unread && 'font-medium'">{{ message.from }}</span>
              <span class="min-w-0 flex-1 truncate">
                <span class="text-neutral-strong">{{ message.subject }}</span>
                <span class="text-neutral-subtle max-sm:hidden"> · {{ message.preview }}</span>
              </span>
            </div>
          </d-list-cell>
          <d-list-cell align="right">
            <span class="text-xs text-neutral-subtle tabular-nums">{{ message.time }}</span>
          </d-list-cell>
        </d-list-row>
      </d-list-items>
      <d-list-status v-if="!visible.length">
        <d-empty-state title="No messages" description="Nothing matches this filter.">
          <template #icon><d-icon-inbox /></template>
        </d-empty-state>
      </d-list-status>
    </d-list>
  </d-content-shell>
</template>
