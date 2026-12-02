<script setup lang="ts">
type Status = "Active" | "Invited" | "Suspended"
interface Member {
  id: number
  name: string
  email: string
  role: string
  team: string
  status: Status
  joined: string
  storage: number
  note: string
}

const members: Member[] = [
  {
    id: 1,
    name: "Alex Morgan",
    email: "alex@example.com",
    role: "Owner",
    team: "Leadership",
    status: "Active",
    joined: "2024-02-12",
    storage: 18.4,
    note: "Set up the workspace and manages billing for the whole organization",
  },
  {
    id: 2,
    name: "Sam Lee",
    email: "sam@example.com",
    role: "Admin",
    team: "Operations",
    status: "Active",
    joined: "2024-05-03",
    storage: 6.2,
    note: "Handles onboarding",
  },
  {
    id: 3,
    name: "Robin Park",
    email: "robin@example.com",
    role: "Member",
    team: "Design",
    status: "Invited",
    joined: "2026-11-02",
    storage: 0,
    note: "Invite sent, waiting for a reply",
  },
  {
    id: 4,
    name: "Jordan Blake",
    email: "jordan@example.com",
    role: "Member",
    team: "Engineering",
    status: "Active",
    joined: "2025-01-21",
    storage: 42.9,
    note: "Uploads recordings of every team meeting, which is why storage is high",
  },
  {
    id: 5,
    name: "Casey Nguyen",
    email: "casey@example.com",
    role: "Member",
    team: "Engineering",
    status: "Suspended",
    joined: "2025-03-14",
    storage: 3.1,
    note: "Paused while on leave",
  },
  {
    id: 6,
    name: "Taylor Reed",
    email: "taylor@example.com",
    role: "Admin",
    team: "Finance",
    status: "Active",
    joined: "2024-09-30",
    storage: 11.7,
    note: "Owns invoices and exports",
  },
  {
    id: 7,
    name: "Morgan Diaz",
    email: "morgan@example.com",
    role: "Member",
    team: "Design",
    status: "Active",
    joined: "2025-08-08",
    storage: 27.5,
    note: "Keeps the shared asset library",
  },
  {
    id: 8,
    name: "Jamie Fox",
    email: "jamie@example.com",
    role: "Member",
    team: "Support",
    status: "Invited",
    joined: "2026-11-15",
    storage: 0,
    note: "Invite sent",
  },
]

const tones = { Active: "success", Invited: "info", Suspended: "warning" } as const
const date = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeZone: "UTC" })
const formatDate = (value: string) => date.format(new Date(value))
const formatStorage = (value: number) => `${value.toFixed(1)} GB`
const few = members.slice(0, 4)

// Sorting, selection, columns and pages together, the way an app wires a data table
const search = ref("")
const sort = useTableSort<"name" | "role" | "joined" | "storage">({ key: "name", direction: "ascending" })
const columns = reactive({ role: true, status: true, joined: true, storage: true })
const page = ref(1)
const perPage = 5
const filtered = computed(() => {
  const query = search.value.trim().toLowerCase()
  const rows = members.filter((member) => !query || `${member.name} ${member.email}`.toLowerCase().includes(query))
  const key = sort.key
  if (!key) return rows
  const order = sort.direction === "ascending" ? 1 : -1
  return rows.toSorted((a, b) => (a[key] < b[key] ? -order : a[key] > b[key] ? order : 0))
})
const paged = computed(() => filtered.value.slice((page.value - 1) * perPage, page.value * perPage))
const selection = useTableSelection(() => paged.value.map((member) => member.id))
const columnCount = computed(() => 2 + Object.values(columns).filter(Boolean).length)
watch(search, () => (page.value = 1))

const opened = ref<number>()
const loading = ref(true)
</script>

<template>
  <k-page title="Table" description="Rows and columns of data on a native table.">
    <k-section>
      <d-table aria-label="Members" class="w-full">
        <d-table-header>
          <d-table-row>
            <d-table-head>Name</d-table-head>
            <d-table-head>Role</d-table-head>
            <d-table-head>Status</d-table-head>
            <d-table-head>Joined</d-table-head>
            <d-table-head numeric>Storage</d-table-head>
          </d-table-row>
        </d-table-header>
        <d-table-body>
          <d-table-row v-for="member in few" :key="member.id">
            <d-table-cell>{{ member.name }}</d-table-cell>
            <d-table-cell class="text-neutral-subtle">{{ member.role }}</d-table-cell>
            <d-table-cell>
              <d-badge :tone="tones[member.status]">{{ member.status }}</d-badge>
            </d-table-cell>
            <d-table-cell class="text-neutral-subtle">{{ formatDate(member.joined) }}</d-table-cell>
            <d-table-cell numeric>{{ formatStorage(member.storage) }}</d-table-cell>
          </d-table-row>
        </d-table-body>
      </d-table>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-full flex-col gap-8">
        <d-table v-for="size in ['md', 'sm'] as const" :key="size" :size="size" :aria-label="`Members, ${size}`">
          <d-table-header>
            <d-table-row>
              <d-table-head>Name</d-table-head>
              <d-table-head>Email</d-table-head>
              <d-table-head numeric>Storage</d-table-head>
            </d-table-row>
          </d-table-header>
          <d-table-body>
            <d-table-row v-for="member in members.slice(0, 3)" :key="member.id">
              <d-table-cell>{{ member.name }}</d-table-cell>
              <d-table-cell class="text-neutral-subtle">{{ member.email }}</d-table-cell>
              <d-table-cell numeric>{{ formatStorage(member.storage) }}</d-table-cell>
            </d-table-row>
          </d-table-body>
        </d-table>
      </div>
    </k-section>

    <k-section title="Data table">
      <div class="flex w-full min-w-0 flex-col gap-3">
        <d-table-selection-bar
          v-if="selection.count"
          :count="selection.count"
          size="sm"
          class="px-4"
          @clear="selection.clear()"
        >
          <d-button size="sm">
            <template #leading><d-icon-archive /></template>
            Archive
          </d-button>
          <d-button size="sm" tone="danger">
            <template #leading><d-icon-trash /></template>
            Remove
          </d-button>
        </d-table-selection-bar>
        <div v-else class="flex items-center gap-2 px-4">
          <d-input v-model="search" size="sm" placeholder="Search members" aria-label="Search members" class="max-w-64">
            <template #leading><d-icon-search class="size-4" /></template>
          </d-input>
          <d-dropdown>
            <d-dropdown-trigger>
              <d-button size="sm" class="ml-auto">
                <template #leading><d-icon-columns-3 /></template>
                Columns
              </d-button>
            </d-dropdown-trigger>
            <d-dropdown-content align="end">
              <d-dropdown-label>Show columns</d-dropdown-label>
              <d-dropdown-checkbox-item
                v-for="(_, column) in columns"
                :key="column"
                v-model="columns[column]"
                @select="$event.preventDefault()"
              >
                {{ kitchenLabel(column) }}
              </d-dropdown-checkbox-item>
            </d-dropdown-content>
          </d-dropdown>
        </div>

        <d-table aria-label="Members" layout="fixed">
          <d-table-header>
            <d-table-row>
              <d-table-head class="w-11">
                <d-checkbox
                  :model-value="selection.all"
                  :indeterminate="selection.some"
                  aria-label="Select all on this page"
                  @update:model-value="selection.toggleAll($event)"
                />
              </d-table-head>
              <d-table-head :sort="sort.of('name')" @update:sort="sort.set('name', $event)">Name</d-table-head>
              <d-table-head
                v-if="columns.role"
                class="w-24"
                :sort="sort.of('role')"
                @update:sort="sort.set('role', $event)"
              >
                Role
              </d-table-head>
              <d-table-head v-if="columns.status" class="w-28">Status</d-table-head>
              <d-table-head
                v-if="columns.joined"
                class="w-32"
                :sort="sort.of('joined')"
                @update:sort="sort.set('joined', $event)"
              >
                Joined
              </d-table-head>
              <d-table-head
                v-if="columns.storage"
                numeric
                class="w-28"
                :sort="sort.of('storage')"
                @update:sort="sort.set('storage', $event)"
              >
                Storage
              </d-table-head>
            </d-table-row>
          </d-table-header>
          <d-table-body>
            <d-table-row v-for="member in paged" :key="member.id" :selected="selection.has(member.id)">
              <d-table-cell shrink>
                <d-checkbox
                  :model-value="selection.has(member.id)"
                  :aria-label="`Select ${member.name}`"
                  @update:model-value="selection.toggle(member.id, $event)"
                />
              </d-table-cell>
              <d-table-cell>
                <div class="flex min-w-0 flex-col">
                  <span class="truncate">{{ member.name }}</span>
                  <span class="truncate text-neutral-subtle">{{ member.email }}</span>
                </div>
              </d-table-cell>
              <d-table-cell v-if="columns.role" class="text-neutral-subtle">{{ member.role }}</d-table-cell>
              <d-table-cell v-if="columns.status">
                <d-badge :tone="tones[member.status]">{{ member.status }}</d-badge>
              </d-table-cell>
              <d-table-cell v-if="columns.joined" class="text-neutral-subtle">
                {{ formatDate(member.joined) }}
              </d-table-cell>
              <d-table-cell v-if="columns.storage" numeric>{{ formatStorage(member.storage) }}</d-table-cell>
            </d-table-row>
            <d-table-status v-if="!paged.length" :columns="columnCount">
              <d-empty-state title="No members found" description="Try a different name or email." />
            </d-table-status>
          </d-table-body>
        </d-table>

        <div class="flex items-center justify-between gap-3 px-4">
          <span class="text-sm text-neutral-subtle tabular-nums">{{ filtered.length }} members</span>
          <d-pagination
            v-if="filtered.length > perPage"
            v-model:page="page"
            size="sm"
            :total="filtered.length"
            :items-per-page="perPage"
          />
        </div>
      </div>
    </k-section>

    <k-section title="Clickable rows">
      <d-table aria-label="Members" class="w-full">
        <d-table-header>
          <d-table-row>
            <d-table-head>Name</d-table-head>
            <d-table-head>Team</d-table-head>
            <d-table-head shrink><span class="sr-only">Actions</span></d-table-head>
          </d-table-row>
        </d-table-header>
        <d-table-body>
          <d-table-row v-for="member in few" :key="member.id" :selected="opened === member.id">
            <d-table-cell>
              <d-table-primary-action :aria-label="`Open ${member.name}`" @click="opened = member.id" />
              {{ member.name }}
            </d-table-cell>
            <d-table-cell class="text-neutral-subtle">{{ member.team }}</d-table-cell>
            <d-table-cell shrink>
              <d-dropdown>
                <d-dropdown-trigger>
                  <d-button size="sm" variant="ghost" :aria-label="`More for ${member.name}`">
                    <template #leading><d-icon-more-horizontal /></template>
                  </d-button>
                </d-dropdown-trigger>
                <d-dropdown-content align="end">
                  <d-dropdown-item>Change role</d-dropdown-item>
                  <d-dropdown-item tone="danger">Remove</d-dropdown-item>
                </d-dropdown-content>
              </d-dropdown>
            </d-table-cell>
          </d-table-row>
        </d-table-body>
      </d-table>
    </k-section>

    <k-section title="In a card">
      <d-card title="Members" description="People in this workspace" flush class="w-full">
        <template #actions><d-button size="sm">Invite</d-button></template>
        <d-table aria-label="Members" :layer="2">
          <d-table-header>
            <d-table-row>
              <d-table-head>Name</d-table-head>
              <d-table-head>Role</d-table-head>
              <d-table-head numeric>Storage</d-table-head>
            </d-table-row>
          </d-table-header>
          <d-table-body>
            <d-table-row v-for="member in members.slice(0, 3)" :key="member.id">
              <d-table-cell>{{ member.name }}</d-table-cell>
              <d-table-cell class="text-neutral-subtle">{{ member.role }}</d-table-cell>
              <d-table-cell numeric>{{ formatStorage(member.storage) }}</d-table-cell>
            </d-table-row>
          </d-table-body>
        </d-table>
      </d-card>
    </k-section>

    <k-section title="Sticky header and column">
      <d-table aria-label="Members" sticky-header sticky-column class="h-72 w-full">
        <d-table-header>
          <d-table-row>
            <d-table-head class="min-w-40">Name</d-table-head>
            <d-table-head>Email</d-table-head>
            <d-table-head>Role</d-table-head>
            <d-table-head>Team</d-table-head>
            <d-table-head>Status</d-table-head>
            <d-table-head>Joined</d-table-head>
            <d-table-head numeric>Storage</d-table-head>
          </d-table-row>
        </d-table-header>
        <d-table-body>
          <d-table-row v-for="member in members" :key="member.id">
            <d-table-head>{{ member.name }}</d-table-head>
            <d-table-cell class="text-neutral-subtle">{{ member.email }}</d-table-cell>
            <d-table-cell class="text-neutral-subtle">{{ member.role }}</d-table-cell>
            <d-table-cell class="text-neutral-subtle">{{ member.team }}</d-table-cell>
            <d-table-cell>
              <d-badge :tone="tones[member.status]">{{ member.status }}</d-badge>
            </d-table-cell>
            <d-table-cell class="text-neutral-subtle">{{ formatDate(member.joined) }}</d-table-cell>
            <d-table-cell numeric>{{ formatStorage(member.storage) }}</d-table-cell>
          </d-table-row>
        </d-table-body>
      </d-table>
    </k-section>

    <k-section title="Long text">
      <div class="flex w-full flex-col gap-8">
        <d-table v-for="mode in ['truncate', 'wrap'] as const" :key="mode" :aria-label="`Notes, ${mode}`">
          <d-table-header>
            <d-table-row>
              <d-table-head>Name</d-table-head>
              <d-table-head>Note</d-table-head>
              <d-table-head>Team</d-table-head>
            </d-table-row>
          </d-table-header>
          <d-table-body>
            <d-table-row v-for="member in few" :key="member.id">
              <d-table-cell>{{ member.name }}</d-table-cell>
              <d-table-cell :truncate="mode === 'truncate'" :wrap="mode === 'wrap'" class="text-neutral-subtle">
                {{ member.note }}
              </d-table-cell>
              <d-table-cell class="text-neutral-subtle">{{ member.team }}</d-table-cell>
            </d-table-row>
          </d-table-body>
        </d-table>
      </div>
    </k-section>

    <k-section title="Footer">
      <d-table aria-label="Storage by member" class="w-full">
        <d-table-header>
          <d-table-row>
            <d-table-head>Name</d-table-head>
            <d-table-head>Team</d-table-head>
            <d-table-head numeric>Storage</d-table-head>
          </d-table-row>
        </d-table-header>
        <d-table-body>
          <d-table-row v-for="member in few" :key="member.id">
            <d-table-cell>{{ member.name }}</d-table-cell>
            <d-table-cell class="text-neutral-subtle">{{ member.team }}</d-table-cell>
            <d-table-cell numeric>{{ formatStorage(member.storage) }}</d-table-cell>
          </d-table-row>
        </d-table-body>
        <d-table-footer>
          <d-table-row>
            <d-table-cell :colspan="2">Total</d-table-cell>
            <d-table-cell numeric>{{
              formatStorage(few.reduce((sum, member) => sum + member.storage, 0))
            }}</d-table-cell>
          </d-table-row>
        </d-table-footer>
      </d-table>
    </k-section>

    <k-section title="Loading">
      <div class="flex w-full flex-col gap-3">
        <d-switch v-model="loading" label="Loading" />
        <d-table aria-label="Members" layout="fixed" :busy="loading">
          <d-table-header>
            <d-table-row>
              <d-table-head>Name</d-table-head>
              <d-table-head class="w-32">Role</d-table-head>
              <d-table-head numeric class="w-28">Storage</d-table-head>
            </d-table-row>
          </d-table-header>
          <d-table-body v-if="loading">
            <d-table-row v-for="index in 3" :key="index">
              <d-table-cell><d-skeleton shape="text" class="my-0.75 w-32" /></d-table-cell>
              <d-table-cell><d-skeleton shape="text" class="my-0.75 w-16" /></d-table-cell>
              <d-table-cell numeric><d-skeleton shape="text" class="my-0.75 ml-auto w-14" /></d-table-cell>
            </d-table-row>
          </d-table-body>
          <d-table-body v-else>
            <d-table-row v-for="member in members.slice(0, 3)" :key="member.id">
              <d-table-cell>{{ member.name }}</d-table-cell>
              <d-table-cell class="text-neutral-subtle">{{ member.role }}</d-table-cell>
              <d-table-cell numeric>{{ formatStorage(member.storage) }}</d-table-cell>
            </d-table-row>
          </d-table-body>
        </d-table>
      </div>
    </k-section>

    <k-section title="Empty">
      <d-table aria-label="Invites" class="w-full">
        <d-table-header>
          <d-table-row>
            <d-table-head>Email</d-table-head>
            <d-table-head>Role</d-table-head>
            <d-table-head>Sent</d-table-head>
          </d-table-row>
        </d-table-header>
        <d-table-body>
          <d-table-status :columns="3">
            <d-empty-state title="No open invites" description="People you invite show up here until they join.">
              <template #icon><d-icon-users /></template>
              <template #actions><d-button size="sm">Invite people</d-button></template>
            </d-empty-state>
          </d-table-status>
        </d-table-body>
      </d-table>
    </k-section>
  </k-page>
</template>
