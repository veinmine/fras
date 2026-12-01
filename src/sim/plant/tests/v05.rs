//! Boilers, fireboxes and chimneys (boilers spec 11): round and flat
//! ratings, firebox multiblocks and their pairing, heat per block, economy,
//! dampers and bellows on a big firebox, smoke, and worlds from before 0.5.

use super::*;
use crate::sim::chimney::Chimney;
use crate::sim::multi::firebox::Idle;
use crate::sim::multi::shape::Cuboid;
use crate::sim::steam::{economy, fail};

/// A boiler or tank of `size` at `min`, full and at the boil, holding `bar`.
fn shell(w: &mut Works, kind: ShellKind, min: Pos, size: [i32; 3], bar: f64) {
    for q in (Cuboid { min, size }).positions() {
        let saved = Saved {
            water: BOILER_WATER,
            temp: 100.0,
            steam: bar * crate::sim::steam::BOILER_STEAM,
            ..Saved::default()
        };
        w.insert(q, Spec::new(Kind::Shell(kind)), Some(saved));
    }
}

/// Firebox blocks filling `size` at `min`, the holder fed coal.
fn fire(w: &mut Works, min: Pos, size: [i32; 3]) {
    for q in (Cuboid { min, size }).positions() {
        w.insert(q, Spec::new(Kind::Firebox).with_dir(Dir::North), None);
    }
    w.set_heat(min, COAL);
}

fn run(w: &mut Works, world: &World, steps: usize) {
    for _ in 0..steps {
        w.step(world);
        top_up(w);
    }
}

#[test]
fn round_boilers_get_the_full_rating_and_flat_ones_two_thirds() {
    let world = World::default();
    for (kind, size, red) in [
        (ShellKind::IronBoiler, [2, 4, 2], fail::IRON_BOILER),
        (ShellKind::IronBoiler, [1, 1, 16], fail::IRON_BOILER),
        (ShellKind::IronBoiler, [2, 4, 1], 4.0),
        (ShellKind::IronBoiler, [2, 1, 2], 4.0),
        (ShellKind::CopperBoiler, [1, 4, 1], fail::COPPER_BOILER),
        (
            ShellKind::CopperBoiler,
            [2, 1, 2],
            fail::COPPER_BOILER * 2.0 / 3.0,
        ),
    ] {
        let mut w = Works::new();
        shell(&mut w, kind, p(0, 0, 0), size, 1.0);
        w.insert(
            p(0, size[1], 0),
            Spec::new(Kind::Dome { iron: false }),
            None,
        );
        w.step(&world);
        assert_eq!(w.shells.len(), 1, "{size:?} forms");
        assert!((w.shells[0].rating() - red).abs() < 1e-9, "{size:?}");
        assert!((w.gauge(p(0, 0, 0)).red - red).abs() < 1e-9, "{size:?}");
    }
    // Tanks keep their rating whatever their shape.
    let c = Cuboid {
        min: p(0, 0, 0),
        size: [1, 2, 3],
    };
    assert_eq!(ShellKind::Tank.rating_of(&c), fail::STEAM_TANK);
    // 17 iron blocks are too many.
    let mut w = Works::new();
    shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [1, 1, 17], 0.0);
    w.step(&world);
    assert!(w.shells.is_empty());
}

#[test]
fn a_flat_boiler_over_its_new_red_line_climbs_the_failure_ladder() {
    // A world from before 0.5: a 1×2×4 iron boiler at 5 bar, fine at 6.
    let world = World::default();
    let mut w = Works::new();
    shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [1, 2, 4], 5.0);
    w.insert(p(0, 2, 0), Spec::new(Kind::Dome { iron: false }), None);
    w.step(&world);
    assert!(w.gauge(p(0, 0, 0)).bar > 4.5);
    assert!(w.shells[0].timer > 0.0, "the warning timer runs");
}

#[test]
fn heat_and_burn_rate_per_block() {
    let world = World::default();
    // A 2×2×4 iron barrel (16 blocks) on a 2×2×1 firebox: 100% economy.
    let mut w = Works::new();
    shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [2, 4, 2], 0.0);
    fire(&mut w, p(0, -1, 0), [2, 1, 2]);
    run(&mut w, &world, 2);
    assert_eq!(w.fireboxes.len(), 1);
    let f = w.fire(p(1, -1, 1)).unwrap();
    assert_eq!(f.factor, 8.0);
    assert!((f.economy - 1.0).abs() < 1e-9);
    assert!((w.shells[0].heat - 8.0 * COAL).abs() < 1e-6);
    // Every block of it burns the one fire, four times as fast as a block.
    assert_eq!(w.burn_factor(p(1, -1, 1)), 8.0);
    assert_eq!(w.firebox_holder(p(1, -1, 1)), p(0, -1, 0));
    assert_eq!(w.firebox_boilers(p(1, -1, 0)), 1);
}

/// Economy at r = 2, 4 and 8: the firebox sets the power, the boiler per
/// firebox block the steam per fuel (spec 4).
#[test]
fn economy_by_boiler_blocks_per_firebox_block() {
    let world = World::default();
    for (fire_size, want) in [([2, 1, 2], 1.0), ([2, 1, 1], 1.2), ([2, 2, 2], 0.75)] {
        let mut w = Works::new();
        shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [2, 4, 2], 0.0);
        let min = p(0, -fire_size[1], 0);
        fire(&mut w, min, fire_size);
        run(&mut w, &world, 2);
        let f = w.fire(min).unwrap();
        assert!(
            (f.economy - want).abs() < 1e-9,
            "{fire_size:?}: {}",
            f.economy
        );
        let blocks = (fire_size[0] * fire_size[1] * fire_size[2]) as f64;
        let heat = COAL * 2.0 * blocks * want;
        assert!((w.shells[0].heat - heat).abs() < 1e-6, "{fire_size:?}");
        // Steam per unit of fuel burnt follows the economy.
        let per_fuel = w.shells[0].heat / f.burn_rate();
        assert!((per_fuel - COAL * want).abs() < 1e-6);
    }
    // The 2×2×4 on a 2×1×1 makes 20% more steam per coal than a 2×2×2 on it.
    let mut a = Works::new();
    shell(&mut a, ShellKind::IronBoiler, p(0, 0, 0), [2, 2, 2], 0.0);
    fire(&mut a, p(0, -1, 0), [2, 1, 1]);
    run(&mut a, &world, 2);
    assert!((a.fire(p(0, -1, 0)).unwrap().economy - 1.0).abs() < 1e-9);
}

#[test]
fn a_damper_and_bellows_on_a_four_block_firebox() {
    let world = World::default();
    let mut w = Works::new();
    shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [2, 4, 2], 0.0);
    w.insert(p(0, 4, 0), Spec::new(Kind::Dome { iron: false }), None);
    fire(&mut w, p(0, -1, 0), [2, 1, 2]);
    // Three bellows on its west and north faces: two count.
    let bs = [p(-1, -1, 0), p(-1, -1, 1), p(0, -1, -1)];
    w.insert(bs[0], Spec::new(Kind::Bellows).with_dir(Dir::East), None);
    w.insert(bs[1], Spec::new(Kind::Bellows).with_dir(Dir::East), None);
    w.insert(bs[2], Spec::new(Kind::Bellows).with_dir(Dir::South), None);
    let spin = |w: &mut Works, which: &[Pos]| {
        for &b in &bs {
            let omega = if which.contains(&b) { 64.0 } else { 0.0 };
            w.set_rot(
                b,
                Rot {
                    omega,
                    ..Rot::default()
                },
            );
        }
    };
    spin(&mut w, &bs[..1]);
    run(&mut w, &world, 2);
    assert_eq!(w.bellows_target(bs[0]), Some(p(0, -1, 0)));
    assert_eq!(w.bellows_target(bs[1]), Some(p(0, -1, 0)));
    assert_eq!(
        w.bellows_target(bs[2]),
        None,
        "a third bellows doesn't count"
    );
    // One of two at full speed: a quarter extra.
    assert!((w.fire(p(0, -1, 0)).unwrap().boost - 0.25).abs() < 1e-9);
    spin(&mut w, &bs);
    run(&mut w, &world, 1);
    assert!((w.fire(p(0, -1, 0)).unwrap().boost - 0.5).abs() < 1e-9);
    let full = w.shells[0].heat;
    assert!((full - 8.0 * COAL * 1.5).abs() < 1e-6);
    // A damper shut by redstone: heat and burn rate fall together.
    let mut d = Spec::new(Kind::Damper).with_dir(Dir::North);
    d.powered = true;
    w.insert(p(1, -1, -1), d, None);
    let mut half = false;
    for _ in 0..30 {
        spin(&mut w, &bs);
        run(&mut w, &world, 1);
        let f = w.fire(p(0, -1, 0)).unwrap();
        assert!((w.burn_factor(p(0, -1, 0)) - 8.0 * f.damper).abs() < 1e-9);
        assert!((w.shells[0].heat - full * f.damper).abs() < 1e-6);
        half |= f.damper > 0.3 && f.damper < 0.7;
    }
    assert!(half);
    assert_eq!(w.burn_factor(p(0, -1, 0)), 0.0);
}

#[test]
fn without_a_chimney_a_firebox_smokes_and_gives_half_its_heat() {
    let world = World::default();
    let mut w = Works::new();
    shell(&mut w, ShellKind::CopperBoiler, p(0, 0, 0), [1, 4, 1], 0.0);
    fire(&mut w, p(0, -1, 0), [1, 1, 1]);
    run(&mut w, &world, 1);
    // Before the game looks, it burns as if it had one.
    assert_eq!(w.chimney(p(0, -1, 0)), None);
    assert!((w.shells[0].heat - 2.0 * COAL).abs() < 1e-6);
    let fires = w.fireboxes();
    assert_eq!(fires.len(), 1);
    let (_, cube, _) = fires[0];
    w.set_chimney(cube, Chimney::Blocked(p(1, 5, 0)));
    run(&mut w, &world, 1);
    let f = w.fire(p(0, -1, 0)).unwrap();
    assert!(f.smoking());
    assert!((w.shells[0].heat - COAL).abs() < 1e-6);
    // Fuel burns at the normal rate: half of it is wasted.
    assert_eq!(w.burn_factor(p(0, -1, 0)), 2.0);
    w.set_chimney(
        cube,
        Chimney::Open {
            height: 4,
            top: p(1, 3, 0),
        },
    );
    run(&mut w, &world, 1);
    assert!(!w.fire(p(0, -1, 0)).unwrap().smoking());
    assert!((w.shells[0].heat - 2.0 * COAL).abs() < 1e-6);
    // An unlit firebox doesn't smoke.
    w.set_chimney(cube, Chimney::None);
    w.set_heat(p(0, -1, 0), 0.0);
    run(&mut w, &world, 1);
    assert!(!w.fire(p(0, -1, 0)).unwrap().smoking());
    // The chimney survives a rebuild that finds the same firebox.
    w.insert(p(5, 5, 5), Spec::new(Kind::Dome { iron: false }), None);
    run(&mut w, &world, 1);
    assert_eq!(w.chimney(p(0, -1, 0)), Some(Chimney::None));
}

#[test]
fn long_fireboxes_and_fireboxes_too_big_for_their_boiler_heat_nothing() {
    let world = World::default();
    let mut w = Works::new();
    shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [1, 1, 8], 0.0);
    // 1×1×3 under it: not a box.
    fire(&mut w, p(0, -1, 0), [1, 1, 3]);
    run(&mut w, &world, 1);
    assert_eq!(w.refusal(p(0, -1, 1)), Some(&Refusal::NotBox));
    assert_eq!(w.shells[0].heat, 0.0);
    // 2×2×3 beside it is a box of 12, but the boiler takes 4.
    let mut w = Works::new();
    shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [1, 1, 8], 0.0);
    fire(&mut w, p(1, -1, 0), [2, 2, 3]);
    run(&mut w, &world, 1);
    assert_eq!(
        w.firebox_at(p(1, 0, 0)).unwrap().boiler,
        Err(Idle::TooBig {
            blocks: 12,
            takes: 4
        })
    );
    assert_eq!(w.shells[0].heat, 0.0);
}

/// A world from before 0.5: several 1-block fireboxes on one boiler. The
/// first by position heats it, at twice the old heat; touching ones join.
#[test]
fn old_fireboxes_load_as_one_block_fireboxes() {
    let world = World::default();
    let orders: [&[Pos]; 2] = [
        &[p(0, -1, 0), p(-1, 0, 1), p(2, 0, 1)],
        &[p(2, 0, 1), p(-1, 0, 1), p(0, -1, 0)],
    ];
    for order in orders {
        let mut w = Works::new();
        shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [2, 2, 2], 0.0);
        for q in order {
            w.insert(*q, Spec::new(Kind::Firebox), None);
            w.set_heat(*q, COAL);
        }
        run(&mut w, &world, 1);
        assert_eq!(w.fireboxes.len(), 3);
        // The one below is lowest: it heats.
        assert_eq!(w.firebox_at(p(0, -1, 0)).unwrap().boiler, Ok(0));
        for q in [p(-1, 0, 1), p(2, 0, 1)] {
            assert_eq!(
                w.firebox_at(q).unwrap().boiler,
                Err(Idle::Taken(p(0, -1, 0)))
            );
        }
        assert!((w.shells[0].heat - 2.0 * COAL * economy::economy(8, 1)).abs() < 1e-6);
    }
    // Four old fireboxes under a 2×2×2 now form one 2×1×2 firebox.
    let mut w = Works::new();
    shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [2, 2, 2], 0.0);
    fire(&mut w, p(0, -1, 0), [2, 1, 2]);
    run(&mut w, &world, 1);
    assert_eq!(w.fireboxes.len(), 1);
    assert!((w.shells[0].heat - 8.0 * COAL * 0.75).abs() < 1e-6);
}

/// A firebox touching two boilers heats neither; the door faces away from
/// the boiler and only the bottom row of its door face draws it.
#[test]
fn a_firebox_between_two_boilers_and_its_door() {
    let world = World::default();
    let mut w = Works::new();
    shell(&mut w, ShellKind::CopperBoiler, p(0, 0, 0), [1, 2, 1], 0.0);
    shell(&mut w, ShellKind::CopperBoiler, p(2, 0, 0), [1, 2, 1], 0.0);
    fire(&mut w, p(1, 0, 0), [1, 1, 1]);
    run(&mut w, &world, 1);
    assert_eq!(
        w.firebox_at(p(1, 0, 0)).unwrap().boiler,
        Err(Idle::TwoBoilers)
    );
    // A 1×2×2 firebox east of an iron 2×2×4 barrel, placed facing it.
    let mut w = Works::new();
    shell(&mut w, ShellKind::IronBoiler, p(0, 0, 0), [2, 4, 2], 0.0);
    for q in (Cuboid {
        min: p(2, 0, 0),
        size: [1, 2, 2],
    })
    .positions()
    {
        w.insert(q, Spec::new(Kind::Firebox).with_dir(Dir::West), None);
    }
    run(&mut w, &world, 1);
    let f = w.firebox_at(p(2, 0, 0)).unwrap();
    assert_eq!(f.boiler, Ok(0));
    assert_eq!(f.door, Dir::East);
    let mut looks = w.take_fire_looks();
    looks.sort_by_key(|l| l.0);
    assert_eq!(
        looks,
        vec![
            (p(2, 0, 0), Dir::East, true),
            (p(2, 0, 1), Dir::East, true),
            (p(2, 1, 0), Dir::East, false),
            (p(2, 1, 1), Dir::East, false),
        ]
    );
    // Nothing changed: nothing to tell.
    w.insert(p(9, 9, 9), Spec::new(Kind::Dome { iron: false }), None);
    run(&mut w, &world, 1);
    assert!(w.take_fire_looks().is_empty());
}
