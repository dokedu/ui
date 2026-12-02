<template>
  <k-page title="Empty state" description="What a list or page shows when there's nothing in it yet.">
    <k-section>
      <d-empty-state title="No messages" description="New messages to this workspace show up here.">
        <template #icon><d-icon-inbox /></template>
        <template #actions>
          <d-button variant="solid">
            <template #leading><d-icon-plus /></template>
            Compose
          </d-button>
          <d-button>Learn more</d-button>
        </template>
      </d-empty-state>
    </k-section>

    <k-section title="Start aligned">
      <d-empty-state
        align="start"
        title="No team members"
        description="Invite people to work together in this organization."
      >
        <template #icon><d-icon-users /></template>
        <template #actions><d-button>Invite people</d-button></template>
      </d-empty-state>
    </k-section>

    <k-section title="Text only">
      <d-empty-state title="Nothing found" description="Try another search term." />
    </k-section>
  </k-page>
</template>
