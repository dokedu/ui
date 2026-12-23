use gpui_kit::{Pixels, px};

/// The spacing scale, in steps of 4px like Tailwind's (`S4` = 16px).
///
/// Gaps, padding and margins come from this scale so spacing stays consistent across a kit and its
/// apps. There's no way to pass an arbitrary value; add a step here if a design needs one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Space {
    S0,
    /// 1px, for hairline offsets.
    Px,
    S0_5,
    S1,
    S1_5,
    S2,
    S2_5,
    S3,
    S4,
    S5,
    S6,
    S8,
    S10,
    S12,
    S16,
    S20,
    S24,
}

impl Space {
    pub fn px(self) -> Pixels {
        px(match self {
            Space::S0 => 0.0,
            Space::Px => 1.0,
            Space::S0_5 => 2.0,
            Space::S1 => 4.0,
            Space::S1_5 => 6.0,
            Space::S2 => 8.0,
            Space::S2_5 => 10.0,
            Space::S3 => 12.0,
            Space::S4 => 16.0,
            Space::S5 => 20.0,
            Space::S6 => 24.0,
            Space::S8 => 32.0,
            Space::S10 => 40.0,
            Space::S12 => 48.0,
            Space::S16 => 64.0,
            Space::S20 => 80.0,
            Space::S24 => 96.0,
        })
    }
}
