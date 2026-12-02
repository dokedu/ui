<script setup lang="ts">
const name = ref("Northwind")
const slug = ref("northwind")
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

const digest = ref(true)
const mentions = ref(false)
const timezone = ref("")
const timezones = [
  { value: "utc", label: "UTC" },
  { value: "berlin", label: "Europe/Berlin" },
  { value: "new-york", label: "America/New York" },
]

const members = [
  { id: 1, name: "Alex Morgan", email: "alex@example.com", role: "Owner" },
  { id: 2, name: "Sam Lee", email: "sam@example.com", role: "Admin" },
  { id: 3, name: "Robin Park", email: "robin@example.com", role: "Member" },
]
const separators = ["inset", "full"] as const
</script>

<template>
  <k-page title="Settings" description="Pages of settings: a header, titled sections and cards of rows.">
    <k-section>
      <d-settings>
        <d-settings-header title="General" description="How the workspace looks to its members." />
        <d-settings-group>
          <d-settings-row title="Logo" description="Shown in the sidebar and in emails.">
            <template #control>
              <d-avatar :name="name" shape="square" />
              <d-button size="sm">Upload</d-button>
            </template>
          </d-settings-row>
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
                <template #leading>dokedu.app/</template>
              </d-input>
            </template>
          </d-settings-row>
        </d-settings-group>
        <d-settings-group>
          <d-settings-row
            title="Public profile"
            description="Anyone with the link can see the workspace name and logo."
          >
            <template #control><d-switch v-model="publicProfile" /></template>
          </d-settings-row>
          <d-settings-row title="Language" description="For emails and new members." control-layout="responsive">
            <template #control><d-select v-model="language" :options="languages" /></template>
          </d-settings-row>
        </d-settings-group>
        <d-settings-section title="Danger zone" description="These changes can't be undone.">
          <d-settings-group>
            <d-settings-row title="Delete workspace" description="Removes the workspace, its members and all data.">
              <template #control><d-button tone="danger">Delete workspace</d-button></template>
            </d-settings-row>
          </d-settings-group>
        </d-settings-section>
      </d-settings>
    </k-section>

    <k-section title="Inline and responsive">
      <div class="flex w-full flex-col gap-4">
        <div v-for="width in ['max-w-xl', 'max-w-xs']" :key="width" class="w-full" :class="width">
          <d-settings-group>
            <d-settings-row title="Email digest" description="A summary of the day, every morning.">
              <template #control><d-switch v-model="digest" /></template>
            </d-settings-row>
            <d-settings-row title="Time zone" description="For digests and due dates." control-layout="responsive">
              <template #control>
                <d-select v-model="timezone" :options="timezones" placeholder="Choose a time zone" />
              </template>
            </d-settings-row>
          </d-settings-group>
        </div>
      </div>
    </k-section>

    <k-section title="Leading">
      <d-settings-group class="max-w-xl">
        <d-settings-row title="Payment method" description="Visa ending in 4242, expires 08/28.">
          <template #leading
            ><d-tone-icon variant="outline" size="lg"><d-icon-credit-card /></d-tone-icon
          ></template>
          <template #control><d-button size="sm">Update</d-button></template>
        </d-settings-row>
        <d-settings-row title="Email" description="alex@example.com">
          <template #leading
            ><d-tone-icon variant="outline" size="lg"><d-icon-mail /></d-tone-icon
          ></template>
          <template #control><d-button size="sm">Manage</d-button></template>
        </d-settings-row>
        <d-settings-row title="Alex Morgan" description="Owner">
          <template #leading><d-avatar name="Alex Morgan" size="lg" /></template>
        </d-settings-row>
      </d-settings-group>
    </k-section>

    <k-section title="Error">
      <d-settings-group class="max-w-xl">
        <d-settings-row title="Name" control-layout="responsive" error="A workspace needs a name.">
          <template #control><d-input placeholder="Workspace name" /></template>
        </d-settings-row>
        <d-settings-row title="Mentions" description="Notify me when someone mentions me." error="Turn on email first.">
          <template #control><d-switch v-model="mentions" /></template>
        </d-settings-row>
      </d-settings-group>
    </k-section>

    <k-section v-for="separator in separators" :key="separator" :title="kitchenLabel(separator)">
      <d-settings-group :separator="separator" class="max-w-xl">
        <d-settings-row title="Email digest" description="A summary of the day, every morning.">
          <template #control><d-switch v-model="digest" /></template>
        </d-settings-row>
        <d-settings-row title="Mentions" description="Notify me when someone mentions me.">
          <template #control><d-switch v-model="mentions" /></template>
        </d-settings-row>
      </d-settings-group>
    </k-section>

    <k-section title="Group header">
      <d-settings-group class="max-w-xl">
        <d-settings-group-header title="Notifications" description="Where updates reach you." />
        <d-settings-row title="Email digest" description="A summary of the day, every morning.">
          <template #control><d-switch v-model="digest" /></template>
        </d-settings-row>
        <d-settings-row title="Mentions" description="Notify me when someone mentions me.">
          <template #control><d-switch v-model="mentions" /></template>
        </d-settings-row>
      </d-settings-group>
    </k-section>

    <k-section title="Section">
      <d-settings class="max-w-xl">
        <d-settings-section title="Notifications" description="Where updates reach you.">
          <d-settings-group>
            <d-settings-row title="Email digest" description="A summary of the day, every morning.">
              <template #control><d-switch v-model="digest" /></template>
            </d-settings-row>
          </d-settings-group>
        </d-settings-section>
      </d-settings>
    </k-section>

    <k-section title="List">
      <d-settings-group class="max-w-xl">
        <d-settings-group-header title="Members" description="People with access to this workspace.">
          <template #actions>
            <d-button variant="ghost" size="sm">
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
    </k-section>

    <k-section title="Empty list">
      <d-settings-group class="max-w-xl">
        <d-settings-group-header title="Invites" description="People who haven't joined yet.">
          <template #actions>
            <d-button size="sm">
              <template #leading><d-icon-plus /></template>
              Invite
            </d-button>
          </template>
        </d-settings-group-header>
        <d-list aria-label="Invites">
          <d-list-status>
            <d-empty-state title="No open invites" description="People you invite show up here.">
              <template #icon><d-icon-mail /></template>
            </d-empty-state>
          </d-list-status>
        </d-list>
      </d-settings-group>
    </k-section>
  </k-page>
</template>
