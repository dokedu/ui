<script setup lang="ts">
const defaultSeats = ref(5)
const seats = ref(5)
const smallSeats = ref(5)
const fieldSeats = ref(5)
const price = ref(12.5)
const share = ref(0.25)
const empty = ref<number>()
</script>

<template>
  <k-page title="Number field" description="A number input with steppers.">
    <k-section>
      <div class="w-40">
        <d-number-field v-model="defaultSeats" :min="1" :max="10" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-40 flex-col gap-3">
        <d-number-field v-model="seats" :min="1" :max="10" />
        <d-number-field v-model="smallSeats" size="sm" :min="1" :max="10" />
      </div>
    </k-section>

    <k-section title="Formatted">
      <div class="flex w-40 flex-col gap-3">
        <d-number-field
          v-model="price"
          :step="0.5"
          :min="0"
          :format-options="{ style: 'currency', currency: 'EUR' }"
          locale="de-DE"
        />
        <d-number-field v-model="share" :step="0.05" :min="0" :max="1" :format-options="{ style: 'percent' }" />
        <d-number-field v-model="empty" placeholder="Empty" />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-56 flex-col gap-4">
        <d-field label="Seats" description="Between 1 and 10">
          <d-number-field v-model="fieldSeats" :min="1" :max="10" />
        </d-field>
        <d-field label="Members" error="The team has more members than that">
          <d-number-field :model-value="2" />
        </d-field>
        <d-field label="Disabled">
          <d-number-field :model-value="3" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
