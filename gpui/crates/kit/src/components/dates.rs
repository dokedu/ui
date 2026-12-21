//! Civil values shared by the standalone calendars, segmented editors and picker popovers.
//! Incomplete segments stay editable without inventing a date. Observe the entity for changes.
pub use jiff::{
    ToSpan,
    civil::{Date, Time},
};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TimeGranularity {
    Hour,
    #[default]
    Minute,
    Second,
}

#[derive(Clone, Copy)]
pub struct DateState {
    pub(super) today: Date,
    pub(super) month: Date,
    pub(super) cursor: Date,
    pub(super) start: Option<Date>,
    pub(super) end: Option<Date>,
    pub(super) range: bool,
    pub(super) clock: bool,
    pub(super) time_only: bool,
    pub(super) hour24: bool,
    pub(super) precision: TimeGranularity,
    pub(super) german: bool,
    pub(super) monday: bool,
    pub(super) two: bool,
    bounds: Option<(Date, Date)>,
    hours: Option<(Time, Time)>,
    unavailable: Option<fn(Date) -> bool>,
    pub(super) preview: Option<Date>,
    pub(super) open: bool,
    // Month/day/year twice, followed by hour (0..23), minute, second, period.
    pub(super) parts: [Option<i32>; 10],
    typing: Option<(usize, i32, usize, std::time::Instant)>,
}
impl DateState {
    pub fn today() -> Date {
        jiff::Zoned::now().date()
    }
    pub fn date(value: Option<Date>) -> Self {
        let today = Self::today();
        let cursor = value.unwrap_or(today);
        let mut state = Self {
            today,
            month: cursor.first_of_month(),
            cursor,
            start: value,
            end: None,
            range: false,
            clock: false,
            time_only: false,
            hour24: false,
            precision: TimeGranularity::Minute,
            german: false,
            monday: false,
            two: false,
            bounds: None,
            hours: None,
            unavailable: None,
            preview: None,
            open: false,
            parts: [None; 10],
            typing: None,
        };
        state.sync_dates();
        state
    }
    pub fn range(value: Option<(Date, Date)>) -> Self {
        let mut state = Self::date(value.map(|v| v.0));
        state.range = true;
        state.end = value.map(|v| v.1);
        state.sync_dates();
        state
    }
    pub fn time(value: Option<Time>) -> Self {
        Self { time_only: true, ..Self::date_time(None, value) }
    }
    pub fn date_time(date: Option<Date>, time: Option<Time>) -> Self {
        let mut state = Self::date(date);
        state.clock = true;
        if let Some(t) = time {
            state.parts[6..9].copy_from_slice(&[t.hour(), t.minute(), t.second()].map(|v| Some(v as i32)));
        }
        state.parts[9] = Some(state.parts[6].unwrap_or(0) / 12);
        state
    }
    pub fn start(&self) -> Option<Date> {
        self.start
    }
    pub fn end(&self) -> Option<Date> {
        self.end
    }
    pub fn time_value(&self) -> Option<Time> {
        let minute = if self.precision == TimeGranularity::Hour { 0 } else { self.parts[7]? };
        let second = if self.precision == TimeGranularity::Second { self.parts[8]? } else { 0 };
        Time::new(self.parts[6]? as i8, minute as i8, second as i8, 0).ok()
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn german(mut self) -> Self {
        self.german = true;
        self.monday = true;
        self
    }
    pub fn monday_first(mut self) -> Self {
        self.monday = true;
        self
    }
    pub fn two_months(mut self) -> Self {
        self.two = true;
        self.fit_month();
        self
    }
    pub fn hour_cycle_24(mut self) -> Self {
        self.hour24 = true;
        self
    }
    pub fn granularity(mut self, value: TimeGranularity) -> Self {
        self.precision = value;
        self
    }
    pub fn date_bounds(mut self, min: Date, max: Date) -> Self {
        assert!(min <= max);
        self.bounds = Some((min, max));
        self.cursor = self.cursor.clamp(min, max);
        self.month = self.cursor.first_of_month();
        self.fit_month();
        self
    }
    pub fn time_bounds(mut self, min: Time, max: Time) -> Self {
        assert!(min <= max);
        self.hours = Some((min, max));
        self
    }
    pub fn unavailable(mut self, predicate: fn(Date) -> bool) -> Self {
        self.unavailable = Some(predicate);
        self
    }
    pub(super) fn blocked(&self, date: Date) -> bool {
        self.unavailable.is_some_and(|f| f(date))
    }
    pub(super) fn in_bounds(&self, date: Date) -> bool {
        date.year() > 0 && self.bounds.is_none_or(|(a, b)| (a..=b).contains(&date))
    }
    fn allowed(&self, date: Date) -> bool {
        self.in_bounds(date) && !self.blocked(date)
    }
    fn clear_span(&self, mut a: Date, b: Date) -> bool {
        if let Some(blocked) = self.unavailable {
            while a < b {
                if blocked(a) {
                    return false;
                }
                a += 1.day();
            }
        }
        true
    }
    pub fn invalid(&self) -> bool {
        self.start.is_some_and(|d| !self.allowed(d))
            || self.end.is_some_and(|d| !self.allowed(d))
            || self.start.zip(self.end).is_some_and(|(a, b)| a > b || !self.clear_span(a, b))
            || self.hours.zip(self.time_value()).is_some_and(|((a, b), t)| !(a..=b).contains(&t))
    }
    pub(super) fn band(&self) -> Option<(Date, Date)> {
        if !self.range {
            return None;
        }
        let a = self.start?;
        if let Some(b) = self.end {
            return Some((a, b));
        }
        let b = self.preview?;
        self.span(a, b)
    }
    fn span(&self, a: Date, b: Date) -> Option<(Date, Date)> {
        let (a, b) = (a.min(b), a.max(b));
        (self.allowed(a) && self.allowed(b) && self.clear_span(a, b)).then_some((a, b))
    }
    pub(super) fn choose(&mut self, day: Date) {
        if !self.allowed(day) {
            return;
        }
        self.preview = None;
        if self.range
            && self.end.is_none()
            && let Some(anchor) = self.start
        {
            let Some((a, b)) = self.span(anchor, day) else {
                return;
            };
            self.start = Some(a);
            self.end = Some(b);
        } else {
            self.start = if self.range && self.start == Some(day) && self.end == Some(day) { None } else { Some(day) };
            self.end = None;
        }
        if self.clock && self.time_value().is_none() {
            self.parts[6..].copy_from_slice(&[Some(9), Some(0), Some(0), Some(0)]);
        }
        self.typing = None;
        self.sync_dates();
        self.reveal(day);
        if !self.clock && (!self.range || self.end.is_some()) {
            self.open = false;
        }
    }
    fn fit_month(&mut self) {
        if self.two && self.month.year() == 9999 && self.month.month() == 12 {
            self.month -= 1.month();
        }
    }
    pub(super) fn reveal(&mut self, day: Date) {
        self.cursor = day;
        let month = day.first_of_month();
        if self.month != month && !(self.two && self.month + 1.month() == month) {
            self.month = if self.two && month > self.month { month - 1.month() } else { month };
            self.fit_month();
        }
    }
    pub(super) fn set_open(&mut self, open: bool) {
        self.open = open;
        self.preview = None;
        if open {
            let mut day = self.start.unwrap_or(self.today);
            if let Some((a, b)) = self.bounds {
                day = day.clamp(a, b);
            }
            self.cursor = day;
            self.month = day.first_of_month();
            self.fit_month();
        }
    }
    pub(super) fn adjacent(&self, delta: i32) -> Option<Date> {
        let m = self.month.checked_add(delta.months()).ok()?;
        let last = m.checked_add(i32::from(self.two).months()).ok()?;
        (m.year() > 0 && self.bounds.is_none_or(|(a, b)| m >= a.first_of_month() && last <= b.first_of_month()))
            .then_some(m)
    }
    pub(super) fn navigate(&mut self, key: &str, shift: bool) -> bool {
        let day = self.cursor;
        let pos = (day.weekday().to_sunday_zero_offset() - self.monday as i8).rem_euclid(7);
        let span = match key {
            "left" => (-1).day(),
            "right" => 1.day(),
            "up" => (-7).days(),
            "down" => 7.days(),
            "home" => (-pos).days(),
            "end" => (6 - pos).days(),
            "pageup" | "pagedown" => {
                let n = if key == "pageup" { -1 } else { 1 };
                if shift { n.years() } else { n.months() }
            }
            _ => return false,
        };
        let mut target = day.saturating_add(span);
        if let Some((a, b)) = self.bounds {
            target = target.clamp(a, b);
        }
        if self.in_bounds(target) {
            self.reveal(target);
            self.preview = self.range.then_some(target);
        }
        true
    }
    fn sync_dates(&mut self) {
        for (fields, value) in self.parts[..6].chunks_mut(3).zip([self.start, self.end]) {
            fields.copy_from_slice(
                &value
                    .map(|d| [Some(d.month() as i32), Some(d.day() as i32), Some(d.year() as i32)])
                    .unwrap_or_default(),
            );
        }
    }
    fn day_limit(&self, base: usize) -> i32 {
        let y = self.parts[base + 2].unwrap_or(2000);
        let m = self.parts[base].unwrap_or(1);
        Date::new(y as i16, m as i8, 1).unwrap().days_in_month() as i32
    }
    fn sync_edit(&mut self, part: usize, popup: bool) {
        if part >= 6 {
            if popup && self.start.is_none() && self.time_value().is_some() {
                self.start = Some(self.today);
                self.sync_dates();
            }
            return;
        }
        let base = part / 3 * 3;
        let max = self.day_limit(base);
        let [m, d, y] = &mut self.parts[base..base + 3] else { unreachable!() };
        // Keep the original day while typing a month or year: Feb 29 can be valid again
        // once the final digit is entered. Expose a valid civil value in the meantime.
        let day = d.map(|day| day.min(max));
        if self.typing.is_none() || part == base + 1 {
            *d = day;
        }
        let value = match (*m, day, *y) {
            (Some(m), Some(d), Some(y)) => Date::new(y as i16, m as i8, d as i8).ok(),
            _ => None,
        };
        if base == 0 { self.start = value } else { self.end = value }
    }
    fn period(&mut self, pm: i32) {
        self.parts[9] = Some(pm);
        self.parts[6] = self.parts[6].map(|v| v % 12 + 12 * pm);
    }
    pub(super) fn change(&mut self, part: usize, key: &str, popup: bool) -> Option<bool> {
        if !matches!(key, "up" | "down" | "backspace" | "delete" | "p" | "P" | "a" | "A")
            && !key.as_bytes().first().is_some_and(u8::is_ascii_digit)
        {
            return None;
        }
        let prior = self.typing.take();
        if let Some((previous, ..)) = prior
            && previous != part
        {
            self.sync_edit(previous, popup);
        }
        if matches!(key, "delete" | "backspace") {
            if part != 9 {
                self.parts[part] = None;
                self.sync_edit(part, popup);
            }
            return Some(false);
        }
        if part == 9 {
            let pm = match key {
                "up" | "down" => 1 - self.parts[9].unwrap_or(0),
                s if s.eq_ignore_ascii_case("p") => 1,
                s if s.eq_ignore_ascii_case("a") => 0,
                _ => return None,
            };
            self.period(pm);
            return Some(false);
        }
        let (min, max, default) = match part {
            0 | 3 => (1, 12, self.today.month() as i32),
            1 | 4 => (1, self.day_limit(part - 1), self.today.day() as i32),
            2 | 5 => (1, 9999, self.today.year() as i32),
            6 => (0, 23, if self.time_only { 0 } else { 9 }),
            _ => (0, 59, 0),
        };
        let mut advance = false;
        let value = match key {
            "up" | "down" => {
                let delta = if key == "up" { 1 } else { -1 };
                self.parts[part].map_or(default.min(max), |v| (v + delta - min).rem_euclid(max - min + 1) + min)
            }
            v => {
                let digit = v.parse::<i32>().ok().filter(|v| (0..=9).contains(v))?;
                let (mut value, mut len) = (digit, 1);
                let twelve = part == 6 && !self.hour24;
                let limit = if twelve { 12 } else { max };
                if let Some((p, n, l, at)) = prior
                    && p == part
                    && at.elapsed().as_secs_f32() < 1.
                    && n * 10 + digit <= limit
                {
                    value += 10 * n;
                    len += l;
                }
                advance = len == if limit == 9999 { 4 } else { 2 } || value * 10 > limit;
                if !advance {
                    self.typing = Some((part, value, len, std::time::Instant::now()))
                }
                if value == 0 && min > 0 && !advance {
                    return Some(false);
                }
                if twelve { value % 12 + 12 * self.parts[9].unwrap_or(0) } else { value.max(min) }
            }
        };
        self.parts[part] = Some(value);
        if part == 6 {
            self.parts[9] = Some(value / 12)
        }
        self.sync_edit(part, popup);
        Some(advance)
    }

    pub(super) fn finish(&mut self, popup: bool) {
        if let Some((part, ..)) = self.typing.take() {
            self.sync_edit(part, popup);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backwards_range_and_unavailable_interior() {
        let friday = Date::new(2025, 1, 31).unwrap();
        let mut state = DateState::range(None).unavailable(|d| matches!(d.weekday().to_sunday_zero_offset(), 0 | 6));
        state.choose(friday);
        state.choose(friday + 3.days());
        assert_eq!(state.end(), None);
        state.choose(friday - 4.days());
        assert_eq!((state.start(), state.end()), (Some(friday - 4.days()), Some(friday)));
    }
    #[test]
    fn leap_year_and_period_edits() {
        let mut state =
            DateState::date_time(Some(Date::new(2028, 2, 29).unwrap()), Some(Time::new(9, 30, 0, 0).unwrap()));
        state.change(2, "up", false);
        assert_eq!(state.start().unwrap().day(), 28);
        state.change(9, "p", false);
        assert_eq!(state.time_value().unwrap().hour(), 21);
    }
}
