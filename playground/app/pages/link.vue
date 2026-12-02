<template>
  <k-page title="Link" description="A text link in the accent color.">
    <k-section>
      <p class="text-neutral-subtle">
        Invite people from the <d-link to="/button">members page</d-link>, or read
        <d-link to="https://example.com">
          how roles work
          <template #trailing><d-icon-link /></template>
        </d-link>
        first.
      </p>
    </k-section>

    <k-section title="Sizes">
      <d-link to="/" class="text-xs">Extra small</d-link>
      <d-link to="/">Small</d-link>
      <d-link to="/" class="text-base">Base</d-link>
    </k-section>

    <k-section title="Icons">
      <d-link to="/">
        <template #leading><d-icon-arrow-left /></template>
        Back to workspace
      </d-link>
    </k-section>

    <k-section title="Plain">
      <span class="flex items-center gap-3 text-neutral-subtle">
        <d-link variant="plain" to="https://example.com/team/website" class="text-neutral">
          <template #leading><d-icon-folder /></template>
          team/website
        </d-link>
        <d-link variant="plain" to="https://example.com/team/website/commit/4f2a91c" class="font-mono">
          4f2a91c
        </d-link>
      </span>
    </k-section>

    <k-section title="New tab">
      <d-link to="https://example.com">Opens in a new tab</d-link>
      <d-link to="https://example.com" :new-tab="false">Opens here</d-link>
      <d-link to="/" new-tab>Internal, in a new tab</d-link>
    </k-section>

    <k-section title="Truncate">
      <div class="w-40">
        <d-link variant="plain" to="https://example.com" truncate>
          <template #leading><d-icon-folder /></template>
          organization/a-repository-with-a-long-name
        </d-link>
      </div>
    </k-section>

    <k-section title="Without a link">
      <d-link variant="plain" :to="null">
        <template #leading><d-icon-folder /></template>
        team/website
      </d-link>
    </k-section>
  </k-page>
</template>
