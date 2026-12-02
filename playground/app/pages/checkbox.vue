<script setup lang="ts">
const defaultChecked = ref(true)
const notify = ref(true)
const slotLabel = ref(true)
const terms = ref(false)
const channels = ref({ email: true, push: false })

const all = computed({
  get: () => channels.value.email && channels.value.push,
  set: (value: boolean) => {
    channels.value = { email: value, push: value }
  },
})
const some = computed(() => !all.value && (channels.value.email || channels.value.push))
</script>

<template>
  <k-page title="Checkbox" description="Turns one option on or off, often inside a form.">
    <k-section>
      <d-checkbox v-model="defaultChecked" label="Email me about new members" />
    </k-section>

    <k-section title="States">
      <d-checkbox aria-label="Unchecked" />
      <d-checkbox :model-value="true" aria-label="Checked" />
      <d-checkbox indeterminate aria-label="Indeterminate" />
      <d-checkbox disabled aria-label="Disabled" />
      <d-checkbox :model-value="true" disabled aria-label="Disabled and checked" />
    </k-section>

    <k-section title="With a label">
      <div class="flex flex-col gap-2">
        <d-checkbox v-model="notify" label="Email me about new members" />
        <d-checkbox v-model="slotLabel"> Slot label with <strong class="font-medium">formatting</strong> </d-checkbox>
        <d-checkbox label="Disabled" disabled />
      </div>
    </k-section>

    <k-section title="Indeterminate parent">
      <div class="flex flex-col gap-2">
        <d-checkbox v-model="all" :indeterminate="some" label="All channels" />
        <div class="flex flex-col gap-2">
          <d-checkbox v-model="channels.email" label="Email" />
          <d-checkbox v-model="channels.push" label="Push" />
        </div>
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field description="Required to create the organization" error="Accept the terms to continue">
          <d-checkbox v-model="terms" label="I accept the terms" />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
