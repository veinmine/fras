//! The bubble column over a waterlogged vent facing up (waterworks spec 2.6):
//! drawn and pushed by FRAS, not vanilla's bubble column block, which needs
//! soul sand under it.

/// Venting this much or more, mB/s, the column pushes with soul sand's
/// strength; less, proportionally less *(tune)*.
pub const FULL_FLOW: f64 = 100.0;
/// The most blocks of water it rises through *(tune)*.
pub const MAX_HEIGHT: i32 = 16;
/// Soul sand's upward column: each tick an entity in it gains this much
/// upward speed, blocks a tick, up to `TOP_SPEED`.
pub const LIFT: f64 = 0.06;
pub const TOP_SPEED: f64 = 0.7;

/// The column's strength, 0 to 1, from what the vent lets out.
pub fn strength(flow: f64) -> f64 {
    (flow / FULL_FLOW).clamp(0.0, 1.0)
}

/// How many blocks of water the column rises through: the unbroken run of
/// water above the vent (`water(dy)` for the block `dy` above it), at most
/// `MAX_HEIGHT`.
pub fn height(water: impl Fn(i32) -> bool) -> i32 {
    (1..=MAX_HEIGHT).take_while(|&dy| water(dy)).count() as i32
}

/// The upward speed to add this tick to an entity rising at `vy` in a column
/// of `strength`, as soul sand's column would set it: never a pull down.
pub fn push(vy: f64, strength: f64) -> f64 {
    let s = strength.clamp(0.0, 1.0);
    if s <= 0.0 {
        return 0.0;
    }
    ((vy + LIFT * s).min(TOP_SPEED * s) - vy).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strength_follows_the_flow() {
        assert_eq!(strength(0.0), 0.0);
        assert_eq!(strength(50.0), 0.5);
        assert_eq!(strength(100.0), 1.0);
        assert_eq!(strength(400.0), 1.0);
    }

    #[test]
    fn the_column_rises_through_water_up_to_sixteen_blocks() {
        // A 5-deep pool over the vent.
        assert_eq!(height(|dy| dy <= 5), 5);
        // A block in the way stops it.
        assert_eq!(height(|dy| dy != 3), 2);
        assert_eq!(height(|_| false), 0);
        assert_eq!(height(|_| true), MAX_HEIGHT);
    }

    #[test]
    fn the_push_matches_soul_sand_at_full_strength() {
        // From rest: +0.06 a tick, up to 0.7 blocks a tick.
        assert!((push(0.0, 1.0) - LIFT).abs() < 1e-12);
        assert!((push(0.68, 1.0) - 0.02).abs() < 1e-12);
        assert_eq!(push(0.7, 1.0), 0.0);
        // Half strength: half the lift and half the top speed.
        assert!((push(0.0, 0.5) - 0.03).abs() < 1e-12);
        assert_eq!(push(0.35, 0.5), 0.0);
        // Sinking things are lifted, rising faster things aren't slowed.
        assert!((push(-0.2, 1.0) - LIFT).abs() < 1e-12);
        assert_eq!(push(1.0, 1.0), 0.0);
        assert_eq!(push(0.0, 0.0), 0.0);
        // Rising from rest it reaches the top speed in about 12 ticks.
        let mut vy = 0.0;
        let mut n = 0;
        while vy < TOP_SPEED - 1e-9 {
            vy += push(vy, 1.0);
            n += 1;
        }
        assert_eq!(n, 12);
    }
}
