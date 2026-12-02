<template>
  <k-page title="Alert dialog" description="Confirms a consequential action.">
    <k-section>
      <d-alert-dialog>
        <d-alert-dialog-trigger><d-button>Archive team</d-button></d-alert-dialog-trigger>
        <d-alert-dialog-content
          title="Archive the design team?"
          description="Members keep their files, but the team no longer shows in the workspace."
        >
          <d-alert-dialog-footer>
            <d-alert-dialog-cancel><d-button>Cancel</d-button></d-alert-dialog-cancel>
            <d-alert-dialog-action><d-button variant="solid">Archive</d-button></d-alert-dialog-action>
          </d-alert-dialog-footer>
        </d-alert-dialog-content>
      </d-alert-dialog>
    </k-section>

    <k-section title="Destructive">
      <d-alert-dialog>
        <d-alert-dialog-trigger><d-button tone="danger">Delete workspace</d-button></d-alert-dialog-trigger>
        <d-alert-dialog-content
          title="Delete workspace?"
          description="All teams, files and members are removed for good. This can't be undone."
        >
          <d-alert-dialog-footer>
            <d-alert-dialog-cancel><d-button>Cancel</d-button></d-alert-dialog-cancel>
            <d-alert-dialog-action>
              <d-button variant="solid" tone="danger">Delete</d-button>
            </d-alert-dialog-action>
          </d-alert-dialog-footer>
        </d-alert-dialog-content>
      </d-alert-dialog>
    </k-section>

    <k-section title="Neutral, without description">
      <d-alert-dialog>
        <d-alert-dialog-trigger><d-button>Leave team</d-button></d-alert-dialog-trigger>
        <d-alert-dialog-content title="Leave the design team?">
          <d-alert-dialog-footer>
            <d-alert-dialog-cancel><d-button>Stay</d-button></d-alert-dialog-cancel>
            <d-alert-dialog-action><d-button variant="solid">Leave</d-button></d-alert-dialog-action>
          </d-alert-dialog-footer>
        </d-alert-dialog-content>
      </d-alert-dialog>
    </k-section>

    <k-section title="With body">
      <d-alert-dialog>
        <d-alert-dialog-trigger><d-button>Transfer ownership</d-button></d-alert-dialog-trigger>
        <d-alert-dialog-content size="md" title="Transfer ownership?" description="You'll become a regular member.">
          <ul class="mt-3 list-disc pl-5 text-neutral-subtle">
            <li>The new owner manages billing.</li>
            <li>Only they can delete the organization.</li>
          </ul>
          <d-alert-dialog-footer>
            <d-alert-dialog-cancel><d-button>Cancel</d-button></d-alert-dialog-cancel>
            <d-alert-dialog-action><d-button variant="solid">Transfer</d-button></d-alert-dialog-action>
          </d-alert-dialog-footer>
        </d-alert-dialog-content>
      </d-alert-dialog>
    </k-section>
  </k-page>
</template>
