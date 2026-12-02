<script setup lang="ts">
import { CalendarDate, getLocalTimeZone, isWeekend, today, type DateValue } from "@internationalized/date"

const now = today(getLocalTimeZone())
const date = shallowRef(now)
const sizes = shallowRef(now)
const small = shallowRef(now)
const empty = shallowRef<CalendarDate>()
const twoMonths = shallowRef(now)
const bounded = shallowRef(now)
const weekday = shallowRef<CalendarDate>()
const german = shallowRef(now)
const fieldDate = shallowRef(now)
const isUnavailable = (value: DateValue) => isWeekend(value, "en-US")
</script>

<template>
  <k-page title="Date picker" description="A date field with a calendar.">
    <k-section>
      <div class="w-56">
        <d-date-picker v-model="date" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-56 flex-col gap-3">
        <d-date-picker v-model="sizes" />
        <d-date-picker v-model="small" size="sm" />
      </div>
    </k-section>

    <k-section title="Empty">
      <div class="w-56">
        <d-date-picker v-model="empty" />
      </div>
    </k-section>

    <k-section title="Two months">
      <div class="w-56">
        <d-date-picker v-model="twoMonths" :number-of-months="2" />
      </div>
    </k-section>

    <k-section title="Min and max">
      <div class="w-56">
        <d-date-picker v-model="bounded" :min-value="now" :max-value="now.add({ weeks: 2 })" />
      </div>
    </k-section>

    <k-section title="Unavailable dates">
      <div class="w-56">
        <d-date-picker v-model="weekday" :is-date-unavailable="isUnavailable" />
      </div>
    </k-section>

    <k-section title="Locale">
      <div class="w-56">
        <d-date-picker v-model="german" locale="de-DE" />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-56 flex-col gap-4">
        <d-field label="Due date" description="When the task is due">
          <d-date-picker v-model="fieldDate" />
        </d-field>
        <d-field label="Renewal" error="The renewal date has passed">
          <d-date-picker :model-value="now.subtract({ days: 3 })" />
        </d-field>
        <d-field label="Disabled">
          <d-date-picker :model-value="now" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
