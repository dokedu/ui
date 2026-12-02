<script setup lang="ts">
const defaultRole = ref("member")
const role = ref("member")
const plan = ref<string>()
const errorPlan = ref<string>()
const view = ref("list")
const cardPlan = ref("team")
const iconPlan = ref("team")
const disabledPlan = ref("free")
const stackedPlan = ref("team")
const joinedPlan = ref("team")
const joinedRowPlan = ref("team")
const titlePlan = ref("team")
const tonePlan = ref("team")
</script>

<template>
  <k-page title="Radio group" description="Pick one option from a short list.">
    <k-section>
      <d-radio-group v-model="defaultRole">
        <d-radio-group-item value="member" label="Member" />
        <d-radio-group-item value="admin" label="Admin" />
        <d-radio-group-item value="owner" label="Owner" />
      </d-radio-group>
    </k-section>

    <k-section title="Vertical">
      <d-radio-group v-model="role">
        <d-radio-group-item value="member" label="Member" />
        <d-radio-group-item value="admin" label="Admin" />
        <d-radio-group-item value="owner" label="Owner" disabled />
      </d-radio-group>
    </k-section>

    <k-section title="Horizontal">
      <d-radio-group v-model="view" orientation="horizontal">
        <d-radio-group-item value="list" label="List" />
        <d-radio-group-item value="board" label="Board" />
        <d-radio-group-item value="calendar">
          Calendar <span class="text-neutral-subtle">(beta)</span>
        </d-radio-group-item>
      </d-radio-group>
    </k-section>

    <k-section title="Disabled group">
      <d-radio-group model-value="list" disabled>
        <d-radio-group-item value="list" label="List" />
        <d-radio-group-item value="board" label="Board" />
      </d-radio-group>
    </k-section>

    <k-section title="Cards">
      <d-radio-group v-model="cardPlan" orientation="horizontal" class="grid w-full gap-3 sm:grid-cols-3">
        <d-radio-group-card value="free" title="Free" description="For trying things out on your own" />
        <d-radio-group-card value="team" title="Team" description="Up to 20 members and shared workspaces" />
        <d-radio-group-card
          value="organization"
          title="Organization"
          description="Unlimited teams, single sign-on and audit logs"
        />
      </d-radio-group>
    </k-section>

    <k-section title="Cards with icons">
      <d-radio-group v-model="iconPlan" orientation="horizontal" class="grid w-full gap-3 sm:grid-cols-3">
        <d-radio-group-card value="free" title="Free" description="For trying things out on your own">
          <template #leading><d-icon-user class="size-4" /></template>
        </d-radio-group-card>
        <d-radio-group-card value="team" title="Team" description="Up to 20 members and shared workspaces">
          <template #leading><d-icon-users class="size-4" /></template>
        </d-radio-group-card>
        <d-radio-group-card
          value="organization"
          title="Organization"
          description="Unlimited teams, single sign-on and audit logs"
        >
          <template #leading><d-icon-building class="size-4" /></template>
        </d-radio-group-card>
      </d-radio-group>
    </k-section>

    <k-section title="Stacked">
      <d-radio-group v-model="stackedPlan" class="w-full max-w-md">
        <d-radio-group-card value="free" title="Free" description="For trying things out on your own">
          <template #leading><d-icon-user class="size-4" /></template>
        </d-radio-group-card>
        <d-radio-group-card value="team" title="Team" description="Up to 20 members and shared workspaces">
          <template #leading><d-icon-users class="size-4" /></template>
        </d-radio-group-card>
        <d-radio-group-card
          value="organization"
          title="Organization"
          description="Unlimited teams, single sign-on and audit logs"
        >
          <template #leading><d-icon-building class="size-4" /></template>
        </d-radio-group-card>
      </d-radio-group>
    </k-section>

    <k-section title="Joined">
      <d-radio-group v-model="joinedPlan" variant="joined" class="w-full max-w-md">
        <d-radio-group-card value="free" title="Free" description="For trying things out on your own">
          <template #leading><d-icon-user class="size-4" /></template>
        </d-radio-group-card>
        <d-radio-group-card value="team" title="Team" description="Up to 20 members and shared workspaces">
          <template #leading><d-icon-users class="size-4" /></template>
        </d-radio-group-card>
        <d-radio-group-card
          value="organization"
          title="Organization"
          description="Unlimited teams, single sign-on and audit logs"
        >
          <template #leading><d-icon-building class="size-4" /></template>
        </d-radio-group-card>
      </d-radio-group>
    </k-section>

    <k-section title="Joined side by side">
      <d-radio-group v-model="joinedRowPlan" variant="joined" orientation="horizontal" class="w-full">
        <d-radio-group-card value="free" title="Free" description="For trying things out on your own" />
        <d-radio-group-card value="team" title="Team" description="Up to 20 members and shared workspaces" />
        <d-radio-group-card
          value="organization"
          title="Organization"
          description="Unlimited teams, single sign-on and audit logs"
        />
      </d-radio-group>
    </k-section>

    <k-section title="Without description">
      <d-radio-group v-model="titlePlan" orientation="horizontal" class="grid w-full gap-3 sm:grid-cols-3">
        <d-radio-group-card value="free" title="Free">
          <template #leading><d-icon-user class="size-4" /></template>
        </d-radio-group-card>
        <d-radio-group-card value="team" title="Team">
          <template #leading><d-icon-users class="size-4" /></template>
        </d-radio-group-card>
        <d-radio-group-card value="organization" title="Organization">
          <template #leading><d-icon-building class="size-4" /></template>
        </d-radio-group-card>
      </d-radio-group>
    </k-section>

    <k-section title="With tone icons">
      <d-radio-group v-model="tonePlan" class="w-full max-w-md">
        <d-radio-group-card value="free" title="Free" description="For trying things out on your own">
          <template #leading>
            <d-tone-icon tone="success" variant="soft"><d-icon-user /></d-tone-icon>
          </template>
        </d-radio-group-card>
        <d-radio-group-card value="team" title="Team" description="Up to 20 members and shared workspaces">
          <template #leading>
            <d-tone-icon tone="info" variant="soft"><d-icon-users /></d-tone-icon>
          </template>
        </d-radio-group-card>
        <d-radio-group-card
          value="organization"
          title="Organization"
          description="Unlimited teams, single sign-on and audit logs"
        >
          <template #leading>
            <d-tone-icon tone="purple" variant="soft"><d-icon-building /></d-tone-icon>
          </template>
        </d-radio-group-card>
      </d-radio-group>
    </k-section>

    <k-section title="Disabled card">
      <d-radio-group v-model="disabledPlan" orientation="horizontal" class="grid w-full gap-3 sm:grid-cols-3">
        <d-radio-group-card value="free" title="Free" description="For trying things out on your own" />
        <d-radio-group-card value="team" title="Team" description="Up to 20 members and shared workspaces" />
        <d-radio-group-card
          value="organization"
          title="Organization"
          description="Contact sales to unlock this plan"
          disabled
        />
      </d-radio-group>
    </k-section>

    <k-section title="In a field">
      <d-field label="Plan" description="You can change it later" class="w-72">
        <d-radio-group v-model="plan">
          <d-radio-group-item value="team" label="Team" />
          <d-radio-group-item value="organization" label="Organization" />
        </d-radio-group>
      </d-field>
    </k-section>

    <k-section title="Error">
      <d-field label="Plan" :error="errorPlan ? undefined : 'Choose a plan'" class="w-72">
        <d-radio-group v-model="errorPlan">
          <d-radio-group-item value="team" label="Team" />
          <d-radio-group-item value="organization" label="Organization" />
        </d-radio-group>
      </d-field>
    </k-section>
  </k-page>
</template>
