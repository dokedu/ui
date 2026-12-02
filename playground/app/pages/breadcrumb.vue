<script setup lang="ts">
const projects = ["All projects", "Website", "Mobile app", "Design system"]
const project = ref("All projects")

const switcherProjects = [
  "Website",
  "Mobile app",
  "Design system",
  "Marketing",
  "Documentation",
  "Billing",
  "Analytics",
  "Onboarding",
].map((label) => ({ value: label.toLowerCase().replace(/ /g, "-"), label, to: "/breadcrumb" }))
const switcherProject = ref("website")
const projectName = computed(() => switcherProjects.find((option) => option.value === switcherProject.value)?.label)

const environments = [
  { value: "production", label: "production" },
  { value: "staging", label: "staging" },
  { value: "preview", label: "preview" },
]
const environment = ref("production")

const teams = [
  { value: "design", label: "Design" },
  { value: "engineering", label: "Engineering" },
  { value: "support", label: "Support" },
]
const team = ref("design")
const teamName = computed(() => teams.find((option) => option.value === team.value)?.label)

const trail = ["Sessions", "Session 2048", "Task 12", "Subtask 3", "Run 7"]
</script>

<template>
  <k-page title="Breadcrumb" description="Where the page sits in the hierarchy.">
    <k-section>
      <d-breadcrumb>
        <d-breadcrumb-item to="/breadcrumb">Organization</d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-item to="/breadcrumb">Workspace</d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-item current>Members</d-breadcrumb-item>
      </d-breadcrumb>
    </k-section>

    <k-section title="Leading content">
      <d-breadcrumb>
        <d-breadcrumb-item to="/breadcrumb">
          <template #leading><d-avatar name="Acme" shape="square" size="sm" /></template>
          Acme
        </d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-item to="/breadcrumb">
          <template #leading><d-icon-users /></template>
          Team
        </d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-item current>
          <template #leading><d-icon-settings /></template>
          Settings
        </d-breadcrumb-item>
      </d-breadcrumb>
    </k-section>

    <k-section title="Switcher">
      <d-breadcrumb>
        <d-breadcrumb-item to="/breadcrumb">
          <template #leading><d-avatar name="Acme" shape="square" size="sm" /></template>
          Acme
        </d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-switcher
          v-model="switcherProject"
          to="/breadcrumb"
          :options="switcherProjects"
          trigger-label="Switch project"
          search-placeholder="Search projects…"
        >
          <template #leading><d-avatar :name="projectName" shape="square" size="sm" /></template>
          {{ projectName }}
          <template #option-leading="{ option }"><d-avatar :name="option.label" shape="square" size="sm" /></template>
          <template #footer>
            <d-combobox-action>
              <template #leading><d-icon-plus /></template>
              New project
            </d-combobox-action>
          </template>
        </d-breadcrumb-switcher>
        <d-breadcrumb-separator />
        <d-breadcrumb-switcher
          v-model="environment"
          to="/breadcrumb"
          :options="environments"
          trigger-label="Switch environment"
          search-placeholder="Search environments…"
        >
          {{ environment }}
          <template #footer>
            <d-combobox-action>
              <template #leading><d-icon-plus /></template>
              New environment
            </d-combobox-action>
          </template>
        </d-breadcrumb-switcher>
        <d-breadcrumb-separator />
        <d-breadcrumb-item current>Settings</d-breadcrumb-item>
      </d-breadcrumb>
    </k-section>

    <k-section title="Switcher on the label">
      <d-breadcrumb>
        <d-breadcrumb-item to="/breadcrumb">Organization</d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-switcher v-model="team" :options="teams" current search-placeholder="Search teams…">
          <template #leading><d-icon-users /></template>
          {{ teamName }}
        </d-breadcrumb-switcher>
      </d-breadcrumb>
    </k-section>

    <k-section title="Item as a menu trigger">
      <d-breadcrumb>
        <d-breadcrumb-item to="/breadcrumb">
          <template #leading><d-avatar name="Acme" shape="square" size="sm" /></template>
          Acme
        </d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-dropdown>
          <d-dropdown-trigger>
            <d-breadcrumb-item current>
              {{ project }}
              <template #trailing><d-chevron-up-down /></template>
            </d-breadcrumb-item>
          </d-dropdown-trigger>
          <d-dropdown-content>
            <d-dropdown-item v-for="name in projects" :key="name" @select="project = name">
              {{ name }}
              <template v-if="name === project" #trailing><d-icon-check class="size-4" /></template>
            </d-dropdown-item>
          </d-dropdown-content>
        </d-dropdown>
      </d-breadcrumb>
    </k-section>

    <k-section title="Plain item">
      <d-breadcrumb>
        <d-breadcrumb-item to="/breadcrumb">Organization</d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-item>Archived</d-breadcrumb-item>
        <d-breadcrumb-separator />
        <d-breadcrumb-item current>Reports</d-breadcrumb-item>
      </d-breadcrumb>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-full flex-col gap-3">
        <d-breadcrumb v-for="size in ['md', 'sm'] as const" :key="size" :size="size">
          <d-breadcrumb-item to="/breadcrumb">
            <template #leading><d-icon-globe /></template>
            Organization
          </d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item to="/breadcrumb">Workspace</d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item current>{{ size }}</d-breadcrumb-item>
        </d-breadcrumb>
      </div>
    </k-section>

    <k-section title="Separators">
      <div class="flex w-full flex-col gap-3">
        <d-breadcrumb>
          <d-breadcrumb-item to="/breadcrumb">Organization</d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item to="/breadcrumb">Team</d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item current>Slash</d-breadcrumb-item>
        </d-breadcrumb>
        <d-breadcrumb>
          <d-breadcrumb-item to="/breadcrumb">Organization</d-breadcrumb-item>
          <d-breadcrumb-separator><d-chevron-right /></d-breadcrumb-separator>
          <d-breadcrumb-item to="/breadcrumb">Team</d-breadcrumb-item>
          <d-breadcrumb-separator><d-chevron-right /></d-breadcrumb-separator>
          <d-breadcrumb-item current>Chevron</d-breadcrumb-item>
        </d-breadcrumb>
      </div>
    </k-section>

    <k-section title="Overflow">
      <div class="w-md max-w-full min-w-24 resize-x overflow-hidden rounded-lg border border-neutral-subtle p-2">
        <d-breadcrumb>
          <d-breadcrumb-item to="/breadcrumb">
            <template #leading><d-avatar name="Acme" shape="square" size="sm" /></template>
            Acme
          </d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item to="/breadcrumb">
            <template #leading><d-icon-globe /></template>
            Workspace
          </d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item to="/breadcrumb">
            <template #leading><d-icon-users /></template>
            Design team
          </d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item to="/breadcrumb">Projects</d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item to="/breadcrumb">Website</d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item to="/breadcrumb">Pages</d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item current>
            <template #leading><d-icon-settings /></template>
            Settings
          </d-breadcrumb-item>
        </d-breadcrumb>
      </div>
    </k-section>

    <k-section title="Max visible">
      <div class="flex w-full flex-col gap-3">
        <d-breadcrumb :max-visible="2">
          <d-breadcrumb-item to="/breadcrumb">Workspace</d-breadcrumb-item>
          <template v-for="name in trail" :key="name">
            <d-breadcrumb-separator />
            <d-breadcrumb-item to="/breadcrumb">{{ name }}</d-breadcrumb-item>
          </template>
          <d-breadcrumb-separator />
          <d-breadcrumb-item current>Logs</d-breadcrumb-item>
        </d-breadcrumb>
        <d-breadcrumb :max-visible="2" :keep-root="false">
          <d-breadcrumb-item to="/breadcrumb">Workspace</d-breadcrumb-item>
          <template v-for="name in trail" :key="name">
            <d-breadcrumb-separator />
            <d-breadcrumb-item to="/breadcrumb">{{ name }}</d-breadcrumb-item>
          </template>
          <d-breadcrumb-separator />
          <d-breadcrumb-item current>Logs</d-breadcrumb-item>
        </d-breadcrumb>
      </div>
    </k-section>

    <k-section title="Truncated">
      <div class="w-64">
        <d-breadcrumb>
          <d-breadcrumb-item to="/breadcrumb">A workspace with a very long name</d-breadcrumb-item>
          <d-breadcrumb-separator />
          <d-breadcrumb-item current>A team with an even longer name</d-breadcrumb-item>
        </d-breadcrumb>
      </div>
    </k-section>
  </k-page>
</template>
