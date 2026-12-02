<script setup lang="ts">
const roles = [
  { value: "owner", label: "Owner" },
  { value: "admin", label: "Admin" },
  { value: "member", label: "Member" },
  { value: "guest", label: "Guest", disabled: true },
]

const defaultRole = ref("member")
const role = ref("member")
const smallRole = ref("member")
const fieldRole = ref("member")
const fieldEmpty = ref<string>()
const empty = ref<string>()
const team = ref("design")
</script>

<template>
  <k-page title="Select" description="Picks one value from a short list.">
    <k-section>
      <div class="w-72">
        <d-select v-model="defaultRole" :options="roles" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-72 flex-col gap-3">
        <d-select v-model="role" :options="roles" />
        <d-select v-model="smallRole" :options="roles" size="sm" />
      </div>
    </k-section>

    <k-section title="Placeholder">
      <div class="w-72">
        <d-select v-model="empty" :options="roles" placeholder="Choose a role" />
      </div>
    </k-section>

    <k-section title="Groups and icons">
      <div class="w-72">
        <d-select v-model="team">
          <template #leading><d-icon-users /></template>
          <d-select-group>
            <d-select-label>Product</d-select-label>
            <d-select-item value="design">Design</d-select-item>
            <d-select-item value="engineering">Engineering</d-select-item>
            <d-select-item value="research" disabled>Research</d-select-item>
          </d-select-group>
          <d-select-separator />
          <d-select-group>
            <d-select-label>Operations</d-select-label>
            <d-select-item value="support">
              <template #leading><d-icon-inbox /></template>
              Support
            </d-select-item>
            <d-select-item value="finance">
              <template #leading><d-icon-globe /></template>
              Finance
            </d-select-item>
          </d-select-group>
        </d-select>
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="Role" description="What they can change in the workspace">
          <d-select v-model="fieldRole" :options="roles" />
        </d-field>
        <d-field label="Role" error="Choose a role">
          <d-select v-model="fieldEmpty" :options="roles" placeholder="Choose a role" />
        </d-field>
        <d-field label="Disabled">
          <d-select model-value="member" :options="roles" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
