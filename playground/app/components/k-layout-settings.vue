<script setup lang="ts">
// The settings pages of the example app, built from d-settings blocks
const { page = "settings" } = defineProps<{ page?: LayoutSettingsPage }>()

const titles: Record<LayoutSettingsPage, string> = {
  settings: "General",
  "settings-members": "Members",
  "settings-billing": "Billing",
  "settings-profile": "Profile",
  "settings-notifications": "Notifications",
}

const name = ref("Acme")
const slug = ref("acme")
const publicProfile = ref(true)
const language = ref("en")
const languages = [
  { value: "en", label: "English" },
  { value: "de", label: "German" },
  { value: "fr", label: "French" },
]
const nameError = computed(() => (name.value.trim() ? undefined : "A workspace needs a name."))
const slugError = computed(() =>
  /^[a-z0-9-]+$/.test(slug.value) ? undefined : "Use lowercase letters, numbers and hyphens.",
)

const members = [
  { id: 1, name: "Alex Morgan", email: "alex@example.com", role: "Owner" },
  { id: 2, name: "Sam Lee", email: "sam@example.com", role: "Admin" },
  { id: 3, name: "Robin Park", email: "robin@example.com", role: "Member" },
  { id: 4, name: "Jordan Diaz", email: "jordan@example.com", role: "Member" },
]
const defaultRole = ref("member")
const roles = [
  { value: "admin", label: "Admin" },
  { value: "member", label: "Member" },
  { value: "guest", label: "Guest" },
]

const billingEmail = ref("billing@example.com")
const invoices = [
  { id: 1, title: "October", amount: "€240.00" },
  { id: 2, title: "September", amount: "€240.00" },
  { id: 3, title: "August", amount: "€180.00" },
]

const fullName = ref("Alex Morgan")
const email = ref("alex@example.com")
const timezone = ref("berlin")
const timezones = [
  { value: "utc", label: "UTC" },
  { value: "berlin", label: "Europe/Berlin" },
  { value: "new-york", label: "America/New York" },
]

const digest = ref(true)
const mentions = ref(true)
const assigned = ref(true)
const updates = ref(false)
const toast = useToast()
</script>

<template>
  <d-content-shell padded>
    <template #title>
      <d-breadcrumb>
        <d-breadcrumb-item current>{{ titles[page] }}</d-breadcrumb-item>
      </d-breadcrumb>
    </template>

    <d-settings v-if="page === 'settings'" readable>
      <d-settings-header title="General" description="How the workspace looks to its members." />
      <d-settings-group>
        <d-settings-row title="Name" control-layout="responsive" :error="nameError">
          <template #control><d-input v-model="name" /></template>
        </d-settings-row>
        <d-settings-row
          title="URL"
          description="Members sign in at this address."
          control-layout="responsive"
          :error="slugError"
        >
          <template #control>
            <d-input v-model="slug">
              <template #leading>example.com/</template>
            </d-input>
          </template>
        </d-settings-row>
        <d-settings-row title="Public profile" description="Anyone with the link can see the workspace name.">
          <template #control><d-switch v-model="publicProfile" /></template>
        </d-settings-row>
        <d-settings-row title="Language" description="For emails and new members." control-layout="responsive">
          <template #control><d-select v-model="language" :options="languages" /></template>
        </d-settings-row>
      </d-settings-group>
      <d-settings-group>
        <d-settings-group-header title="Members" description="People with access to this workspace.">
          <template #actions>
            <d-button size="sm" variant="ghost" @click="toast.toast({ title: 'Invite member' })">
              <template #leading><d-icon-plus /></template>
              Invite member
            </d-button>
          </template>
        </d-settings-group-header>
        <d-list aria-label="Members">
          <d-list-items>
            <d-list-row v-for="member in members.slice(0, 3)" :key="member.id">
              <d-avatar :name="member.name" size="sm" />
              <d-list-text :title="member.name" :description="member.email" />
              <span class="text-neutral-subtle">{{ member.role }}</span>
            </d-list-row>
          </d-list-items>
        </d-list>
      </d-settings-group>
      <d-settings-section title="Danger zone" description="These changes can't be undone.">
        <d-settings-group>
          <d-settings-row title="Delete workspace" description="Removes the workspace, its members and all data.">
            <template #control>
              <d-button tone="danger" @click="toast.toast({ title: 'Delete workspace' })">Delete workspace</d-button>
            </template>
          </d-settings-row>
        </d-settings-group>
      </d-settings-section>
    </d-settings>

    <d-settings v-else-if="page === 'settings-members'" readable>
      <d-settings-header title="Members" description="Who has access to the workspace, and what they can do." />
      <d-settings-group>
        <d-settings-row title="Default role" description="For people who join with a link." control-layout="responsive">
          <template #control><d-select v-model="defaultRole" :options="roles" /></template>
        </d-settings-row>
      </d-settings-group>
      <d-settings-group>
        <d-settings-group-header title="Members" :description="`${members.length} people`">
          <template #actions>
            <d-button size="sm" variant="ghost" @click="toast.toast({ title: 'Invite member' })">
              <template #leading><d-icon-plus /></template>
              Invite member
            </d-button>
          </template>
        </d-settings-group-header>
        <d-list aria-label="Members">
          <d-list-items>
            <d-list-row v-for="member in members" :key="member.id">
              <d-avatar :name="member.name" size="sm" />
              <d-list-text :title="member.name" :description="member.email" />
              <span class="text-neutral-subtle">{{ member.role }}</span>
            </d-list-row>
          </d-list-items>
        </d-list>
      </d-settings-group>
      <d-settings-group>
        <d-settings-group-header title="Invites" description="People who haven't joined yet." />
        <d-list aria-label="Invites">
          <d-list-status>
            <d-empty-state title="No open invites" description="People you invite show up here.">
              <template #icon><d-icon-mail /></template>
            </d-empty-state>
          </d-list-status>
        </d-list>
      </d-settings-group>
    </d-settings>

    <d-settings v-else-if="page === 'settings-billing'" readable>
      <d-settings-header title="Billing" description="The plan, payment and invoices of the workspace." />
      <d-settings-group>
        <d-settings-row title="Plan" description="Team, billed monthly for 8 seats.">
          <template #control>
            <d-button @click="toast.toast({ title: 'Change plan' })">Change plan</d-button>
          </template>
        </d-settings-row>
        <d-settings-row title="Billing email" description="Invoices go to this address." control-layout="responsive">
          <template #control><d-input v-model="billingEmail" type="email" /></template>
        </d-settings-row>
        <d-settings-row title="Payment method" description="Visa ending in 4242.">
          <template #control>
            <d-button @click="toast.toast({ title: 'Update payment method' })">Update</d-button>
          </template>
        </d-settings-row>
      </d-settings-group>
      <d-settings-group>
        <d-settings-group-header title="Invoices" />
        <d-list aria-label="Invoices">
          <d-list-items>
            <d-list-row v-for="invoice in invoices" :key="invoice.id">
              <d-list-text :title="invoice.title" :description="invoice.amount" />
              <d-button size="sm" variant="ghost" @click="toast.toast({ title: `${invoice.title} invoice` })">
                Download
              </d-button>
            </d-list-row>
          </d-list-items>
        </d-list>
      </d-settings-group>
    </d-settings>

    <d-settings v-else-if="page === 'settings-profile'" readable>
      <d-settings-header title="Profile" description="How you appear to others in the workspace." />
      <d-settings-group>
        <d-settings-row title="Picture" description="Shown next to your name.">
          <template #control>
            <d-avatar :name="fullName" />
            <d-button size="sm" @click="toast.toast({ title: 'Upload picture' })">Upload</d-button>
          </template>
        </d-settings-row>
        <d-settings-row title="Name" control-layout="responsive">
          <template #control><d-input v-model="fullName" /></template>
        </d-settings-row>
        <d-settings-row title="Email" description="For sign-in and notifications." control-layout="responsive">
          <template #control><d-input v-model="email" type="email" /></template>
        </d-settings-row>
        <d-settings-row title="Time zone" description="For digests and due dates." control-layout="responsive">
          <template #control><d-select v-model="timezone" :options="timezones" /></template>
        </d-settings-row>
      </d-settings-group>
    </d-settings>

    <d-settings v-else readable>
      <d-settings-header title="Notifications" description="What reaches you, and where." />
      <d-settings-section title="Email">
        <d-settings-group>
          <d-settings-row title="Daily digest" description="A summary of the day, every morning.">
            <template #control><d-switch v-model="digest" /></template>
          </d-settings-row>
          <d-settings-row title="Product updates" description="News about features, a few times a year.">
            <template #control><d-switch v-model="updates" /></template>
          </d-settings-row>
        </d-settings-group>
      </d-settings-section>
      <d-settings-section title="In the app">
        <d-settings-group>
          <d-settings-row title="Mentions and replies" description="When someone mentions you or replies to you.">
            <template #control><d-switch v-model="mentions" /></template>
          </d-settings-row>
          <d-settings-row title="Assigned to you" description="When a conversation is assigned to you.">
            <template #control><d-switch v-model="assigned" /></template>
          </d-settings-row>
        </d-settings-group>
      </d-settings-section>
    </d-settings>
  </d-content-shell>
</template>
