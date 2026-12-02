<script setup lang="ts">
import { Time } from "@internationalized/date"

const time = shallowRef(new Time(9, 30))
const sizes = shallowRef(new Time(9, 30))
const small = shallowRef(new Time(9, 30))
const empty = shallowRef<Time>()
const twentyFour = shallowRef(new Time(17, 45))
const seconds = shallowRef(new Time(9, 30, 15))
const hours = shallowRef(new Time(14))
const bounded = shallowRef(new Time(10))
const fieldTime = shallowRef(new Time(8))
</script>

<template>
  <k-page title="Time field" description="Types a time segment by segment.">
    <k-section>
      <div class="w-40">
        <d-time-field v-model="time" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-40 flex-col gap-3">
        <d-time-field v-model="sizes" />
        <d-time-field v-model="small" size="sm" />
      </div>
    </k-section>

    <k-section title="Empty">
      <div class="w-40">
        <d-time-field v-model="empty" />
      </div>
    </k-section>

    <k-section title="24-hour">
      <div class="w-40">
        <d-time-field v-model="twentyFour" :hour-cycle="24" />
      </div>
    </k-section>

    <k-section title="Granularity">
      <div class="flex w-40 flex-col gap-3">
        <d-time-field v-model="seconds" granularity="second" />
        <d-time-field v-model="hours" granularity="hour" />
      </div>
    </k-section>

    <k-section title="Min and max">
      <div class="w-40">
        <d-time-field v-model="bounded" :min-value="new Time(9)" :max-value="new Time(17)" />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-56 flex-col gap-4">
        <d-field label="Daily summary" description="Sent to the team at this time">
          <d-time-field v-model="fieldTime" />
        </d-field>
        <d-field label="Meeting" error="The room is booked then">
          <d-time-field :model-value="new Time(11)" />
        </d-field>
        <d-field label="Disabled">
          <d-time-field :model-value="new Time(12)" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
