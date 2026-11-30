//! Firebox heat per block and the boiler's economy (boilers spec 3.3 and 4):
//! the firebox sets the power, the boiler's size per firebox block sets how
//! much steam each fuel item makes.

/// Each firebox block is worth this many 0.4 fireboxes: its heat and its
/// burn rate *(tune)*.
pub const PER_BLOCK: f64 = 2.0;
/// The most a boiler gets from its fire, however big it is.
pub const MAX_ECONOMY: f64 = 1.5;
/// Without a chimney a firebox gives this share of its heat (spec 5.2) *(tune)*.
pub const SMOKE_SHARE: f64 = 0.5;

/// The heat and burn-rate multiplier of a firebox of `blocks` blocks.
pub fn fire_factor(blocks: usize) -> f64 {
    PER_BLOCK * blocks as f64
}

/// The share of a firebox's heat that boils water, from boiler blocks per
/// firebox block: `1.5 · r / (r + 2)` *(tune)*; 100% at 4.
pub fn economy(boiler_blocks: usize, fire_blocks: usize) -> f64 {
    if fire_blocks == 0 {
        return 1.0;
    }
    let r = boiler_blocks as f64 / fire_blocks as f64;
    MAX_ECONOMY * r / (r + 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn economy_by_ratio() {
        assert!(near(economy(4, 2), 0.75));
        assert!(near(economy(4, 1), 1.0));
        assert!(near(economy(16, 4), 1.0));
        assert!(near(economy(12, 2), 1.125));
        assert!(near(economy(8, 1), 1.2));
        assert!(near(economy(16, 1), 4.0 / 3.0));
        assert!(economy(10_000, 1) < MAX_ECONOMY);
    }

    #[test]
    fn heat_and_burn_rate_per_block() {
        assert_eq!(fire_factor(1), 2.0);
        assert_eq!(fire_factor(4), 8.0);
        // The spec's table: coal (1000 kW) on a 2×2×4 iron boiler.
        let steam = |boiler: usize, fire: usize| {
            1000.0 * fire_factor(fire) * economy(boiler, fire) / crate::sim::steam::BOIL_KJ
        };
        assert!(near(steam(4, 1), 80.0));
        assert!(near(steam(8, 2), 160.0));
        assert!(near(steam(16, 2), 192.0));
        assert!(near(steam(16, 4), 320.0));
        assert!(near(steam(16, 8), 480.0));
    }
}
