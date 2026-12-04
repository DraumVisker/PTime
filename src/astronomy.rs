//! Approximate March equinox: Meeus, Astronomical Algorithms, 2nd ed., ch. 27.
//! Delta T: NASA Espenak/Meeus polynomial; supported 2005–2050 only.
use chrono::{DateTime, Utc};

const TERMS: [(f64, f64, f64); 24] = [
    (485., 324.96, 1934.136),
    (203., 337.23, 32964.467),
    (199., 342.08, 20.186),
    (182., 27.85, 445267.112),
    (156., 73.14, 45036.886),
    (136., 171.52, 22518.443),
    (77., 222.54, 65928.934),
    (74., 296.72, 3034.906),
    (70., 243.58, 9037.513),
    (58., 119.81, 33718.147),
    (52., 297.17, 150.678),
    (50., 21.02, 2281.226),
    (45., 247.54, 29929.562),
    (44., 325.15, 31555.956),
    (29., 60.93, 4443.417),
    (18., 155.12, 67555.328),
    (17., 288.79, 4562.452),
    (16., 198.04, 62894.029),
    (14., 199.76, 31436.921),
    (12., 95.39, 14577.848),
    (12., 287.11, 31931.756),
    (12., 320.81, 34777.259),
    (9., 227.73, 1222.114),
    (8., 15.45, 16859.074),
];

/// Estimated UTC instant (UT1 treated as UTC); does not redefine calendar leap years.
pub fn march_equinox(year: i32) -> Option<DateTime<Utc>> {
    if !(2005..=2050).contains(&year) {
        return None;
    }
    let y = f64::from(year - 2000) / 1000.0;
    let j0 = 2_451_623.809_84 + 365_242.374_04 * y + 0.05169 * y.powi(2)
        - 0.00411 * y.powi(3)
        - 0.00057 * y.powi(4);
    let t = (j0 - 2_451_545.0) / 36_525.0;
    let w = (35999.373 * t - 2.47).to_radians();
    let dl = 1.0 + 0.0334 * w.cos() + 0.0007 * (2.0 * w).cos();
    let sum: f64 = TERMS
        .iter()
        .map(|(a, b, c)| a * (b + c * t).to_radians().cos())
        .sum();
    let u = f64::from(year - 2000) + 2.5 / 12.0;
    let delta_t = 62.92 + 0.32217 * u + 0.005589 * u * u;
    let seconds = (j0 + 0.00001 * sum / dl - 2_440_587.5) * 86_400.0 - delta_t;
    DateTime::<Utc>::from_timestamp(seconds.round() as i64, 0)
}
