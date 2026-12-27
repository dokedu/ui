//! CIE LCH with the CSS D50 reference white. Work in f64 until the renderer boundary.
//! Matrices: CSS Color 4, sRGB ↔ XYZ with Bradford adaptation to D50.
const X: f64 = 0.3457 / 0.3585;
const Z: f64 = (1. - 0.3457 - 0.3585) / 0.3585;
const K: f64 = 24389. / 27.;

#[derive(Clone, Copy)]
pub(crate) struct Lch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

pub(crate) fn round(v: f64) -> f64 {
    (v * 1000.).round() / 1000.
}

impl Lch {
    pub fn rgb(rgb: u32) -> Self {
        let [_, r, g, b] = rgb.to_be_bytes();
        Self::srgb([r, g, b].map(|x| f64::from(x) / 255.))
    }
    pub fn srgb([r, g, b]: [f64; 3]) -> Self {
        let linear = |v: f64| {
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        let [r, g, b] = [r, g, b].map(linear);
        let f = |v: f64| if v > 216. / 24389. { v.cbrt() } else { (K * v + 16.) / 116. };
        let y = f(0.22249319175623702 * r + 0.7168870538238823 * g + 0.06061979053616537 * b);
        let l = 116. * y - 16.;
        if r == g && g == b {
            return Self { l, c: 0., h: 0. };
        }
        let x = f((0.436065742824811 * r + 0.3851514688337912 * g + 0.14307845442264197 * b) / X);
        let z = f((0.013923904500943465 * r + 0.09708128566574634 * g + 0.7140993584005155 * b) / Z);
        Self::lab(l, 500. * (x - y), 200. * (y - z))
    }
    fn lab(l: f64, a: f64, b: f64) -> Self {
        Self { l, c: a.hypot(b), h: b.atan2(a).to_degrees().rem_euclid(360.) }
    }
    fn ab(self) -> (f64, f64) {
        let (s, c) = self.h.to_radians().sin_cos();
        (self.c * c, self.c * s)
    }
    pub fn css(self) -> Self {
        Self { l: round(self.l.clamp(0., 100.)), c: round(self.c.clamp(0., 132.)), h: round(self.h) }
    }
    pub fn mix(self, target: Self, t: f64) -> Self {
        let (a, b) = self.ab();
        let (x, y) = target.ab();
        Self::lab(self.l + (target.l - self.l) * t, a + (x - a) * t, b + (y - b) * t)
    }
    pub fn shift(self, delta: f64, chroma: f64) -> Self {
        let room = if delta > 0. { 100. - self.l } else { self.l };
        let amount = delta.abs().min(if self.c > 0. { room * 0.85 } else { room });
        Self { l: self.l + amount.copysign(delta), c: if self.c > 0. { (self.c + chroma).max(0.) } else { 0. }, ..self }
    }
    pub fn white_ink(self) -> bool {
        self.l - 0.075 * self.c <= 65.
    }
    pub fn rgba(self) -> [u8; 4] {
        let [r, g, b] = self.srgb_channels().map(|v| (v * 255.).round() as u8);
        [r, g, b, 255]
    }
    pub fn srgb_channels(self) -> [f64; 3] {
        let (a, b) = self.ab();
        let f = |v: f64| if v > 6. / 29. { v * v * v } else { (116. * v - 16.) / K };
        let t = (self.l + 16.) / 116.;
        let (x, y, z) = (X * f(t + a / 500.), f(t), Z * f(t - b / 200.));
        // GPUI accepts sRGB. Clip only here, after all Lab interpolation.
        let encode = |v: f64| {
            let v = if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1. / 2.4) - 0.055 };
            v.clamp(0., 1.)
        };
        [
            encode(3.1341359569958707 * x - 1.6173863321612538 * y - 0.4906619460083532 * z),
            encode(-0.978795502912089 * x + 1.916254567259524 * y + 0.03344273116131949 * z),
            encode(0.07195537988411677 * x - 0.2289768264158322 * y + 1.405386058324125 * z),
        ]
    }
}
