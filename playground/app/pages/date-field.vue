<script setup lang="ts">
import {
  CalendarDate,
  CalendarDateTime,
  getLocalTimeZone,
  isWeekend,
  today,
  type DateValue,
} from "@internationalized/date"

const now = today(getLocalTimeZone())
const date = shallowRef(now)
const sizes = shallowRef(now)
const small = shallowRef(now)
const empty = shallowRef<CalendarDate>()
const withTime = shallowRef(new CalendarDateTime(now.year, now.month, now.day, 9, 30))
const german = shallowRef(now)
const bounded = shallowRef(now)
const weekday = shallowRef(now)
const fieldDate = shallowRef(now)
const isUnavailable = (value: DateValue) => isWeekend(value, "en-US")
</script>

<template>
  <k-page title="Date field" description="Types a date segment by segment.">
    <k-section>
      <div class="w-56">
        <d-date-field v-model="date" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-56 flex-col gap-3">
        <d-date-field v-model="sizes" />
        <d-date-field v-model="small" size="sm" />
      </div>
    </k-section>

    <k-section title="Empty">
      <div class="w-56">
        <d-date-field v-model="empty" />
      </div>
    </k-section>

    <k-section title="Date and time">
      <div class="w-72">
        <d-date-field v-model="withTime" :hour-cycle="24" />
      </div>
    </k-section>

    <k-section title="Locale">
      <div class="w-56">
        <d-date-field v-model="german" locale="de-DE" />
      </div>
    </k-section>

    <k-section title="Min and max">
      <div class="w-56">
        <d-date-field v-model="bounded" :min-value="now" :max-value="now.add({ weeks: 2 })" />
      </div>
    </k-section>

    <k-section title="Unavailable dates">
      <div class="w-56">
        <d-date-field v-model="weekday" :is-date-unavailable="isUnavailable" />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-56 flex-col gap-4">
        <d-field label="Start date" description="When the workspace opens">
          <d-date-field v-model="fieldDate" />
        </d-field>
        <d-field label="End date" error="The end date is before the start date">
          <d-date-field :model-value="now.subtract({ days: 3 })" />
        </d-field>
        <d-field label="Disabled">
          <d-date-field :model-value="now" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
