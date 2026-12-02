<template>
  <k-page title="Separator" description="A dividing line between groups of content.">
    <k-section>
      <div class="flex w-full flex-col gap-3">
        <p>Workspace</p>
        <d-separator />
        <p>Team</p>
      </div>
    </k-section>

    <k-section title="Vertical">
      <div class="flex h-5 items-center gap-3">
        <span>Members</span>
        <d-separator orientation="vertical" />
        <span>Billing</span>
        <d-separator orientation="vertical" />
        <span>Settings</span>
      </div>
    </k-section>

    <k-section title="With a label">
      <div class="flex w-64 flex-col gap-3">
        <d-button spread>Continue with email</d-button>
        <d-separator label="or" />
        <d-button spread>Continue with a link</d-button>
      </div>
    </k-section>
  </k-page>
</template>
