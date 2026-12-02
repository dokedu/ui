<script setup lang="ts">
const countries = [
  "Austria",
  "Belgium",
  "Denmark",
  "Finland",
  "France",
  "Germany",
  "Ireland",
  "Italy",
  "Netherlands",
  "Norway",
  "Portugal",
  "Spain",
  "Sweden",
  "Switzerland",
].map((name) => ({ value: name.toLowerCase(), label: name }))

const people = [
  { id: "ada", name: "Ada Lovelace", team: "Engineering" },
  { id: "grace", name: "Grace Hopper", team: "Engineering" },
  { id: "alan", name: "Alan Turing", team: "Research" },
  { id: "katherine", name: "Katherine Johnson", team: "Research" },
]
const teams = [...new Set(people.map((person) => person.team))]

const defaultCountry = ref("germany")
const country = ref("germany")
const smallCountry = ref("germany")
const fieldCountry = ref("germany")
const disabledCountry = ref("germany")
const empty = ref<string>()
const picked = ref(["denmark", "norway"])
const members = ref(["ada"])
const assignee = ref("grace")
const assigneeName = computed(() => people.find((person) => person.id === assignee.value)?.name)
</script>

<template>
  <k-page title="Combobox" description="A select with a search, for long lists.">
    <k-section>
      <div class="w-72">
        <d-combobox v-model="defaultCountry" :options="countries" placeholder="Choose a country" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-72 flex-col gap-3">
        <d-combobox v-model="country" :options="countries" />
        <d-combobox v-model="smallCountry" :options="countries" size="sm" />
      </div>
    </k-section>

    <k-section title="Multiple">
      <div class="w-72">
        <d-combobox v-model="picked" :options="countries" multiple placeholder="Choose countries" />
      </div>
    </k-section>

    <k-section title="Groups and custom trigger text">
      <div class="w-72">
        <d-combobox v-model="members" multiple placeholder="Add members" search-placeholder="Search people…">
          <template #leading><d-icon-users /></template>
          <template #value="{ value }">{{ [value].flat().length }} selected</template>
          <d-combobox-group v-for="team in teams" :key="team">
            <d-combobox-label>{{ team }}</d-combobox-label>
            <d-combobox-item
              v-for="person in people.filter((person) => person.team === team)"
              :key="person.id"
              :value="person.id"
            >
              {{ person.name }}
            </d-combobox-item>
          </d-combobox-group>
        </d-combobox>
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="Country" description="Where the organization is registered">
          <d-combobox v-model="fieldCountry" :options="countries" />
        </d-field>
        <d-field label="Country" error="Choose a country">
          <d-combobox v-model="empty" :options="countries" placeholder="Choose a country" />
        </d-field>
        <d-field label="Disabled">
          <d-combobox :model-value="disabledCountry" :options="countries" disabled />
        </d-field>
      </div>
    </k-section>

    <k-section title="Custom trigger and footer">
      <d-combobox v-model="assignee" search-placeholder="Search people…">
        <template #trigger>
          <d-button variant="ghost">
            <template #leading><d-avatar :name="assigneeName" size="sm" /></template>
            {{ assigneeName }}
            <template #trailing><d-chevron-down /></template>
          </d-button>
        </template>
        <d-combobox-item v-for="person in people" :key="person.id" :value="person.id">
          <template #leading><d-avatar :name="person.name" size="sm" /></template>
          {{ person.name }}
        </d-combobox-item>
        <template #footer>
          <d-combobox-action>
            <template #leading><d-icon-plus /></template>
            Invite people
          </d-combobox-action>
        </template>
      </d-combobox>
    </k-section>
  </k-page>
</template>
