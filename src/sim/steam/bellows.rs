//! The bellows (regulation spec 5): shaft-driven air for a firebox, more
//! heat from the same fuel.

/// Working range, load while blowing a fire at full burn, inertia *(tune)*.
pub const MIN_RPM: f64 = 16.0;
pub const MAX_RPM: f64 = 128.0;
pub const LOAD: f64 = 6.0;
pub const INERTIA: f64 = 4.0;
/// The most extra heat, and the speed it saturates at.
pub const MAX_BOOST: f64 = 0.5;
pub const FULL_RPM: f64 = 64.0;

/// The load while blowing a fire that burns at `burn` (its dampers' mean
/// opening, 0 to 1): a throttled fire needs less air.
pub fn load(burn: f64) -> f64 {
    LOAD * burn.clamp(0.0, 1.0)
}

/// The boost at `rpm`: 0 below the working range, up to 50% at 64 RPM.
pub fn boost(rpm: f64) -> f64 {
    let w = rpm.abs();
    if w < MIN_RPM {
        0.0
    } else {
        MAX_BOOST * (w / FULL_RPM).min(1.0)
    }
}

/// How many bellows count on a firebox of `blocks` blocks: one per two
/// blocks, rounded up (boilers spec 6).
pub fn slots(blocks: usize) -> usize {
    blocks.div_ceil(2).max(1)
}

/// A firebox's boost from the boosts of its counted bellows: each blows its
/// share of the fire.
pub fn shared_boost(boosts: &[f64], blocks: usize) -> f64 {
    let n = slots(blocks);
    boosts.iter().take(n).sum::<f64>() / n as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_follows_the_burn_rate() {
        assert_eq!(load(1.0), LOAD);
        assert_eq!(load(0.5), 3.0);
        assert_eq!(load(0.0), 0.0);
        assert_eq!(load(2.0), LOAD);
    }

    #[test]
    fn boost_by_speed() {
        assert_eq!(boost(0.0), 0.0);
        assert_eq!(boost(15.9), 0.0);
        assert_eq!(boost(16.0), 0.125);
        assert_eq!(boost(32.0), 0.25);
        assert_eq!(boost(64.0), 0.5);
        assert_eq!(boost(-100.0), 0.5);
        // A coal firebox at 64 RPM: 1500 kW from the same coal.
        assert_eq!(1000.0 * (1.0 + boost(64.0)), 1500.0);
    }

    #[test]
    fn one_bellows_per_two_firebox_blocks() {
        assert_eq!(slots(1), 1);
        assert_eq!(slots(2), 1);
        assert_eq!(slots(4), 2);
        assert_eq!(slots(5), 3);
        // A 4-block firebox with one bellows at full speed: a quarter extra.
        assert_eq!(shared_boost(&[0.5], 4), 0.25);
        assert_eq!(shared_boost(&[0.5, 0.5], 4), 0.5);
        // A third bellows on a 4-block firebox doesn't count.
        assert_eq!(shared_boost(&[0.5, 0.5, 0.5], 4), 0.5);
        assert_eq!(shared_boost(&[0.5], 1), 0.5);
        assert_eq!(shared_boost(&[], 2), 0.0);
    }
}
