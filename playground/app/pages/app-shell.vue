<template>
  <k-page title="App shell" description="A sidebar that hides completely beside the content shell." wide>
    <k-section frame>
      <template #actions>
        <d-button to="/layouts/app" size="sm">
          Open full screen
          <template #trailing><d-icon-arrow-up-right /></template>
        </d-button>
      </template>
      <k-layout initial="inbox" shortcut />
    </k-section>

    <k-section title="Flat" frame>
      <template #actions>
        <d-button :to="{ path: '/layouts/app', query: { variant: 'flat' } }" size="sm">
          Open full screen
          <template #trailing><d-icon-arrow-up-right /></template>
        </d-button>
      </template>
      <k-layout initial="inbox" variant="flat" />
    </k-section>

    <k-section title="Settings" frame>
      <template #actions>
        <d-button to="/layouts/settings" size="sm">
          Open full screen
          <template #trailing><d-icon-arrow-up-right /></template>
        </d-button>
      </template>
      <k-layout initial="settings" />
    </k-section>

    <k-section title="List and detail" frame>
      <template #actions>
        <d-button to="/layouts/list-detail" size="sm">
          Open full screen
          <template #trailing><d-icon-arrow-up-right /></template>
        </d-button>
      </template>
      <k-layout initial="members" />
    </k-section>
    <k-section title="Resizable sidebar" frame>
      <k-layout initial="inbox" resizable />
    </k-section>
    <d-toast-viewport />
  </k-page>
</template>
