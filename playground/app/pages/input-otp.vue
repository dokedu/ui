<script setup lang="ts">
const defaultCode = ref("")
const code = ref("")
const smallCode = ref("")
const verificationCode = ref("")
const invite = ref("")
</script>

<template>
  <k-page title="Input OTP" description="One box per character for short codes.">
    <k-section>
      <d-input-otp v-model="defaultCode" />
    </k-section>

    <k-section title="Sizes">
      <div class="flex flex-col items-center gap-3">
        <d-input-otp v-model="code" />
        <d-input-otp v-model="smallCode" size="sm" />
      </div>
    </k-section>

    <k-section title="Letters and numbers">
      <d-input-otp v-model="invite" type="text" :length="4" placeholder="·" />
    </k-section>

    <k-section title="Masked">
      <d-input-otp :length="4" mask placeholder="○" />
    </k-section>

    <k-section title="Disabled">
      <d-input-otp model-value="123" disabled />
    </k-section>

    <k-section title="In a field">
      <div class="flex flex-col gap-4">
        <d-field label="Verification code" description="We sent it to your email">
          <d-input-otp v-model="verificationCode" />
        </d-field>
        <d-field label="Verification code" error="This code has expired">
          <d-input-otp model-value="481" />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
