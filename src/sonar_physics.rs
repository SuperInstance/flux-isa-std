//! Sonar physics calculations — Mackenzie 1981 sound speed equation
//! and the Francois-Garrison 1982 absorption equation.
//!
//! Designed for ARM Cortex-A53/A72 — full f64, no FPU limitations.

/// Mackenzie (1981) equation for speed of sound in seawater.
///
/// Parameters:
/// - `temp`: Temperature in °C (range 2–30)
/// - `salinity`: Salinity in PSU (range 25–40)
/// - `depth`: Depth in meters (range 0–8000)
///
/// Returns speed of sound in m/s.
pub fn sound_speed(temp: f64, salinity: f64, depth: f64) -> f64 {
    // Mackenzie 1981: c = 1448.96 + 4.591T - 5.304e-2 T² + 2.374e-4 T³
    //                        + 1.340(S-35) + 1.630e-2 D + 1.675e-7 D²
    //                        - 1.025e-2 T(S-35) - 7.139e-13 T D³
    let t = temp;
    let s = salinity;
    let d = depth;

    1448.96 + 4.591 * t - 5.304e-2 * t * t
        + 2.374e-4 * t * t * t
        + 1.340 * (s - 35.0)
        + 1.630e-2 * d
        + 1.675e-7 * d * d
        - 1.025e-2 * t * (s - 35.0)
        - 7.139e-13 * t * d * d * d
}

/// The acidity that the absorption formula is worked out for. Seawater is close
/// to it, and it matters only below about 10 kHz.
const PH: f64 = 8.0;

/// Sound absorption in seawater, Francois and Garrison (1982), at pH 8.
///
/// Parameters:
/// - `freq_khz`: Frequency in kHz (0.2 to 1000)
/// - `depth`: Depth in meters
/// - `temp`: Temperature in °C
/// - `salinity`: Salinity in PSU (about 30 to 35)
///
/// Returns absorption in dB/km.
pub fn absorption(freq_khz: f64, depth: f64, temp: f64, salinity: f64) -> f64 {
    let (f, t, s, d) = (freq_khz, temp, salinity, depth);
    let kelvin = t + 273.0;
    let speed = 1412.0 + 3.21 * t + 1.19 * s + 0.0167 * d;
    // One salt that takes up sound around its own frequency.
    let salt = |strength: f64, own: f64| strength * own * f * f / (own * own + f * f);

    let boric_acid = salt(
        8.86 / speed * 10f64.powf(0.78 * PH - 5.0),
        2.8 * (s / 35.0).sqrt() * 10f64.powf(4.0 - 1245.0 / kelvin),
    );
    let magnesium_sulfate = salt(
        21.44 * s / speed * (1.0 + 0.025 * t) * (1.0 - 1.37e-4 * d + 6.2e-9 * d * d),
        8.17 * 10f64.powf(8.0 - 1990.0 / kelvin) / (1.0 + 0.0018 * (s - 35.0)),
    );
    // The two lines meet at 20 °C. Some copies of the formula have 4.397e-4 for
    // the first number, and with that they do not.
    let water = if t <= 20.0 {
        4.937e-4 - 2.59e-5 * t + 9.11e-7 * t * t - 1.5e-8 * t * t * t
    } else {
        3.964e-4 - 1.146e-5 * t + 1.45e-7 * t * t - 6.5e-10 * t * t * t
    } * (1.0 - 3.83e-5 * d + 4.9e-10 * d * d);

    boric_acid + magnesium_sulfate + water * f * f
}

/// Wavelength in meters for a given frequency and conditions.
pub fn wavelength(freq_khz: f64, temp: f64, salinity: f64, depth: f64) -> f64 {
    let c = sound_speed(temp, salinity, depth);
    let freq_hz = freq_khz * 1000.0;
    c / freq_hz
}

/// One-way travel time in seconds for a given depth (round-trip / 2).
/// Assumes vertical propagation through a uniform medium.
pub fn travel_time(distance_m: f64, temp: f64, salinity: f64, depth: f64) -> f64 {
    let c = sound_speed(temp, salinity, depth);
    distance_m / c
}

/// Convenience wrapper for sonar calculations
pub struct SonarPhysics;

impl SonarPhysics {
    pub fn sound_speed(temp: f64, salinity: f64, depth: f64) -> f64 {
        sound_speed(temp, salinity, depth)
    }

    pub fn absorption(freq_khz: f64, depth: f64, temp: f64, salinity: f64) -> f64 {
        absorption(freq_khz, depth, temp, salinity)
    }

    pub fn wavelength(freq_khz: f64, temp: f64, salinity: f64, depth: f64) -> f64 {
        wavelength(freq_khz, temp, salinity, depth)
    }

    pub fn travel_time(distance_m: f64, temp: f64, salinity: f64, depth: f64) -> f64 {
        travel_time(distance_m, temp, salinity, depth)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sound_speed_surface() {
        // Fresh-ish water at surface: ~1482 m/s at 20°C, 35 PSU, 0m
        let c = sound_speed(20.0, 35.0, 0.0);
        assert!(
            c > 1500.0 && c < 1530.0,
            "Sound speed {} out of expected range",
            c
        );
    }

    #[test]
    fn test_sound_speed_deep() {
        // Deep water: should be faster due to pressure
        let c_surface = sound_speed(10.0, 35.0, 0.0);
        let c_deep = sound_speed(10.0, 35.0, 4000.0);
        assert!(
            c_deep > c_surface,
            "Deep water should have higher sound speed"
        );
    }

    #[test]
    fn test_wavelength() {
        // At 12 kHz, ~1500 m/s → λ ≈ 0.125m
        let wl = wavelength(12.0, 10.0, 35.0, 0.0);
        assert!(
            wl > 0.10 && wl < 0.15,
            "Wavelength {} out of expected range",
            wl
        );
    }

    #[test]
    fn test_travel_time() {
        // 1500m at ~1500 m/s → ~1 second
        let tt = travel_time(1500.0, 10.0, 35.0, 0.0);
        assert!(
            (tt - 1.0).abs() < 0.05,
            "Travel time {} not close to 1.0s",
            tt
        );
    }

    #[test]
    fn test_absorption_positive() {
        let a = absorption(100.0, 0.0, 10.0, 35.0);
        assert!(a > 0.0, "Absorption should be positive");
    }
}
