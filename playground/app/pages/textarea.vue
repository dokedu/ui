<script setup lang="ts">
const defaultNote = ref("")
const note = ref("")
const smallNote = ref("")
const message = ref("")
const about = ref("")
const bio = ref("Short")
</script>

<template>
  <k-page title="Textarea" description="A multi-line text field.">
    <k-section>
      <div class="w-72">
        <d-textarea v-model="defaultNote" placeholder="Describe the team" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-72 flex-col gap-3">
        <d-textarea v-model="note" placeholder="Medium (default)" />
        <d-textarea v-model="smallNote" size="sm" placeholder="Small" />
      </div>
    </k-section>

    <k-section title="Autosize">
      <div class="w-72">
        <d-textarea v-model="message" autosize :max-height="160" rows="1" placeholder="Write a message" />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="About the team" description="Shown on the team page">
          <d-textarea v-model="about" />
        </d-field>
        <d-field label="Bio" error="Write at least 20 characters">
          <d-textarea v-model="bio" />
        </d-field>
        <d-field label="Disabled">
          <d-textarea model-value="Can't change this" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
