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

/// How far under the surface, blocks, an entity's feet come to rest: a
/// swimmer's head is out, an item floats up the last bit on its own.
pub const REST_DEPTH: f64 = 0.4;
/// Over this many blocks above `REST_DEPTH` the column's speed tapers to
/// nothing, so what it lifts arrives at rest instead of shooting out *(tune)*.
pub const TAPER: f64 = 2.0;
/// The most it slows a thing rising faster than the column, blocks a tick
/// per tick: enough to stop one at the top speed within the taper.
pub const BRAKE: f64 = 0.15;

/// The speed the column carries a thing at whose feet are `depth` blocks
/// under the water's surface: soul sand's top speed down low, tapering to
/// nothing at `REST_DEPTH`.
pub fn target(depth: f64, strength: f64) -> f64 {
    TOP_SPEED * strength.clamp(0.0, 1.0) * ((depth - REST_DEPTH) / TAPER).clamp(0.0, 1.0)
}

/// The upward speed to add this tick to an entity rising at `vy` with its
/// feet `depth` blocks under the surface, in a column of `strength`: lifted
/// as soul sand's column lifts, up to the column's speed there, and slowed
/// near the top so it comes to rest at the surface (no bobbing swimmer, no
/// item launched out of the water). Nothing above `REST_DEPTH`.
pub fn push(vy: f64, strength: f64, depth: f64) -> f64 {
    let s = strength.clamp(0.0, 1.0);
    if s <= 0.0 || depth <= REST_DEPTH {
        return 0.0;
    }
    (target(depth, s) - vy).clamp(-BRAKE, LIFT * s)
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
    fn the_push_matches_soul_sand_down_low() {
        let deep = 10.0;
        // From rest: +0.06 a tick, up to 0.7 blocks a tick.
        assert!((push(0.0, 1.0, deep) - LIFT).abs() < 1e-12);
        assert!((push(0.68, 1.0, deep) - 0.02).abs() < 1e-12);
        assert_eq!(push(0.7, 1.0, deep), 0.0);
        // Half strength: half the lift and half the top speed.
        assert!((push(0.0, 0.5, deep) - 0.03).abs() < 1e-12);
        assert_eq!(push(0.35, 0.5, deep), 0.0);
        // Sinking things are lifted; faster ones are slowed, never pulled down hard.
        assert!((push(-0.2, 1.0, deep) - LIFT).abs() < 1e-12);
        assert_eq!(push(1.0, 1.0, deep), -BRAKE);
        assert_eq!(push(0.0, 0.0, deep), 0.0);
        // Nothing at or above the resting depth.
        assert_eq!(push(0.0, 1.0, REST_DEPTH), 0.0);
        assert_eq!(push(0.5, 1.0, 0.1), 0.0);
        // Rising from rest it reaches the top speed in about 12 ticks.
        let mut vy = 0.0;
        let mut n = 0;
        while vy < TOP_SPEED - 1e-9 {
            vy += push(vy, 1.0, deep);
            n += 1;
        }
        assert_eq!(n, 12);
    }

    /// Ride the column from the bottom of a pool `pool` blocks deep:
    /// each tick the push, then the entity's own `buoy` in water (blocks a
    /// tick, up when positive; gravity out of it), the move and its `drag`. The feet's heights,
    /// from the pool's floor, tick by tick.
    fn ride(pool: f64, drag: f64, buoy: f64, ticks: usize) -> Vec<f64> {
        let (mut y, mut vy) = (0.0, 0.0);
        let mut out = Vec::new();
        for _ in 0..ticks {
            vy += push(vy, 1.0, pool - y) + if y < pool { buoy } else { -0.04 };
            y += vy;
            vy *= drag;
            out.push(y);
        }
        out
    }

    #[test]
    fn an_item_reaches_the_surface_without_leaving_the_water() {
        // An item: almost no drag in water, floating up a little on its own,
        // to bob on the surface as vanilla's do; never thrown out.
        for pool in [3.0, 5.0, 16.0] {
            let path = ride(pool, 0.99, 0.0005, 400);
            let top = path.iter().cloned().fold(f64::MIN, f64::max);
            assert!(top < pool + 0.2, "pool {pool}: rose to {top}");
            assert!(
                path[399] > pool - 1.0,
                "pool {pool}: stuck at {}",
                path[399]
            );
        }
    }

    #[test]
    fn a_swimmer_settles_at_the_surface_without_bobbing() {
        // A player: water drag 0.8 a tick, sinking 0.02 a tick.
        for pool in [3.0, 5.0, 16.0] {
            let path = ride(pool, 0.8, -0.02, 400);
            let last = &path[300..];
            let (lo, hi) = last
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &y| (a.min(y), b.max(y)));
            assert!(hi - lo < 0.02, "pool {pool}: bobs {lo}..{hi}");
            // Feet under the surface, within a block of it: head out.
            assert!(
                hi < pool && lo > pool - 1.0,
                "pool {pool}: rests at {lo}..{hi}"
            );
        }
    }
}
