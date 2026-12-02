<script setup lang="ts">
const secretKey = ref("example-api-key-1234")
const secretToken = ref("")
const defaultName = ref("")
const name = ref("")
const smallName = ref("")
const fieldName = ref("")
const email = ref("not-an-email")
</script>

<template>
  <k-page title="Input" description="A one-line text field.">
    <k-section>
      <div class="w-72">
        <d-input v-model="defaultName" placeholder="Workspace name" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-72 flex-col gap-3">
        <d-input v-model="name" placeholder="Medium (default)" />
        <d-input v-model="smallName" size="sm" placeholder="Small" />
      </div>
    </k-section>

    <k-section title="With icons">
      <div class="w-72">
        <d-input placeholder="Email">
          <template #leading><d-icon-mail class="size-4" /></template>
        </d-input>
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="Name" description="Shown to everyone in the workspace">
          <d-input v-model="fieldName" />
        </d-field>
        <d-field label="Email" error="Enter a valid email address">
          <d-input v-model="email" type="email" />
        </d-field>
        <d-field label="Disabled">
          <d-input model-value="Can't change this" disabled />
        </d-field>
      </div>
    </k-section>

    <k-section title="Secret">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="API key" description="Stored encrypted. Only admins can see it.">
          <d-secret-input v-model="secretKey" />
        </d-field>
        <d-field label="Token" error="Paste a token to continue">
          <d-secret-input v-model="secretToken" placeholder="Paste a token" />
        </d-field>
        <d-field label="Disabled">
          <d-secret-input model-value="example-api-key-1234" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
