<script setup lang="ts">
const sizes = ["lg", "md", "sm"] as const
const { baseURL } = useRuntimeConfig().app
</script>

<template>
  <k-page
    title="Avatar"
    description="A person's or workspace's picture, with initials until it loads or when it fails."
  >
    <k-section>
      <d-avatar name="Ada Lovelace" :src="`${baseURL}avatars/one.svg`" />
    </k-section>

    <k-section v-for="size in sizes" :key="size" :title="kitchenLabel(size)">
      <d-avatar :size="size" name="Ada Lovelace" :src="`${baseURL}avatars/one.svg`" />
      <d-avatar :size="size" name="Ada Lovelace" />
      <d-avatar :size="size" name="workspace" shape="square" />
      <d-avatar :size="size" name="Broken image" :src="`${baseURL}avatars/missing.png`" />
      <d-avatar :size="size" alt="Unknown person"><d-icon-users /></d-avatar>
    </k-section>

    <k-section title="Group">
      <d-avatar-group v-for="size in sizes" :key="size" :size="size" :overflow="4">
        <d-avatar :size="size" name="Ada Lovelace" :src="`${baseURL}avatars/one.svg`" />
        <d-avatar :size="size" name="Grace Hopper" />
        <d-avatar :size="size" name="Alan Turing" :src="`${baseURL}avatars/two.svg`" />
      </d-avatar-group>
    </k-section>

    <k-section title="Square group">
      <d-avatar-group v-for="size in sizes" :key="size" :size="size" shape="square" :overflow="4">
        <d-avatar :size="size" shape="square" name="Design team" />
        <d-avatar :size="size" shape="square" name="Research" />
        <d-avatar :size="size" shape="square" name="Support" />
      </d-avatar-group>
    </k-section>
  </k-page>
</template>
