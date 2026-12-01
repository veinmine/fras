//! 0.6 plant tests: waterworks spec 9 (banks of heat exchangers, wet
//! radiators, the iron dome).

use super::*;
use crate::sim::fluid::exchange;
use crate::sim::plant::build::Role;
use crate::sim::rust::{LEAK_RATE, Stage};

fn hot_source(w: &mut Works, at: Pos, rate: f64) {
    let mut s = Spec::new(Kind::Source);
    s.fluid = Some(Content::HotWater);
    s.amount = rate;
    w.insert(at, s, None);
}

/// A line of `n` exchangers facing up from (0,1,0), fed hot water from below
/// by a creative source and drained above by a creative drain. Returns the
/// blocks.
fn bank(w: &mut Works, n: i32, rate: f64) -> Vec<Pos> {
    hot_source(w, p(0, 0, 0), rate);
    let blocks: Vec<Pos> = (1..=n).map(|y| p(0, y, 0)).collect();
    for q in &blocks {
        w.insert(*q, Spec::new(Kind::Exchanger).with_dir(Dir::Up), None);
    }
    w.insert(p(0, n + 1, 0), Spec::new(Kind::Void), None);
    blocks
}

fn run(w: &mut Works, world: &World, seconds: f64) {
    for _ in 0..(seconds / DT) as usize {
        w.step(world);
    }
}

#[test]
fn a_bank_sums_its_blocks_and_caps_at_two_hundred() {
    let world = World::default();
    for n in [1, 3, 8] {
        let mut w = Works::new();
        let blocks = bank(&mut w, n, 1000.0);
        run(&mut w, &world, 5.0);
        // Every block reads the same bank.
        for q in &blocks {
            let e = w.exchanger_info(*q).unwrap();
            assert_eq!(e.blocks, n as usize);
            assert!((e.power - n as f64 * exchange::IN_AIR).abs() < 1e-9);
        }
        let e = w.exchanger_info(blocks[0]).unwrap();
        let want = (n as f64 * exchange::IN_AIR / exchange::COOL_KJ).min(exchange::THROUGHPUT);
        assert!(
            (e.capacity - want).abs() < 1e-9,
            "bank of {n}: {}",
            e.capacity
        );
        assert_eq!(e.inlet, Some(Content::HotWater));
        assert!((e.took - want).abs() < 1e-6, "bank of {n} took {}", e.took);
        // One conversion: hot water in, water out.
        let (c, f) = w.void_flow(p(0, n + 1, 0)).unwrap();
        assert_eq!(c, Content::Water);
        assert!((f - want).abs() < 1e-6, "bank of {n} gave {f}");
    }
}

#[test]
fn nine_in_a_line_do_not_work() {
    let world = World::default();
    let mut w = Works::new();
    let blocks = bank(&mut w, 9, 1000.0);
    run(&mut w, &world, 2.0);
    for q in &blocks {
        let e = w.exchanger_info(*q).unwrap();
        assert_eq!(e.blocked, Some(ExBlock::TooLong(9)));
        assert_eq!(e.took, 0.0);
    }
    assert!(w.void_flow(p(0, 10, 0)).is_none_or(|(_, f)| f == 0.0));
}

#[test]
fn opposite_facings_do_not_join() {
    let mut w = Works::new();
    w.insert(
        p(0, 1, 0),
        Spec::new(Kind::Exchanger).with_dir(Dir::Up),
        None,
    );
    w.insert(
        p(0, 2, 0),
        Spec::new(Kind::Exchanger).with_dir(Dir::Down),
        None,
    );
    // Side by side across the axis don't join either.
    w.insert(
        p(1, 1, 0),
        Spec::new(Kind::Exchanger).with_dir(Dir::Up),
        None,
    );
    for q in [p(0, 1, 0), p(0, 2, 0), p(1, 1, 0)] {
        assert_eq!(w.bank(q).unwrap(), vec![q]);
    }
    assert_eq!(
        w.role(p(0, 1, 0), Dir::Up),
        Some(Role::Fit(End::ExOut(p(0, 1, 0))))
    );
}

#[test]
fn a_bank_has_one_inlet_and_one_outlet() {
    let mut w = Works::new();
    let blocks = bank(&mut w, 3, 100.0);
    let head = blocks[0];
    assert_eq!(w.role(head, Dir::Down), Some(Role::Fit(End::ExIn(head))));
    assert_eq!(w.role(head, Dir::Up), None);
    assert_eq!(w.role(blocks[1], Dir::Down), None);
    assert_eq!(w.role(blocks[1], Dir::Up), None);
    assert_eq!(
        w.role(blocks[2], Dir::Up),
        Some(Role::Fit(End::ExOut(head)))
    );
    // Side faces are for radiators.
    assert_eq!(w.role(blocks[1], Dir::East), None);
}

#[test]
fn wet_radiators_on_a_bank_count_by_their_own_water() {
    let world = World::default();
    let mut w = Works::new();
    let blocks = bank(&mut w, 2, 1000.0);
    // The first block waterlogged, two wet copper radiators on it, a dry
    // iron one and a leaking wet iron one on the second.
    let mut s = w.parts[&blocks[0]].spec;
    s.wet = true;
    w.update(blocks[0], s);
    for d in [Dir::North, Dir::South] {
        let mut r = Spec::new(Kind::Radiator { copper: true }).with_dir(d);
        r.wet = true;
        w.insert(blocks[0].offset(d), r, None);
    }
    w.insert(
        blocks[1].offset(Dir::East),
        Spec::new(Kind::Radiator { copper: false }).with_dir(Dir::East),
        None,
    );
    let mut r = Spec::new(Kind::Radiator { copper: false }).with_dir(Dir::West);
    r.wet = true;
    r.rust = Stage::Leaking;
    w.insert(blocks[1].offset(Dir::West), r, None);
    run(&mut w, &world, 1.0);
    let e = w.exchanger_info(blocks[1]).unwrap();
    assert_eq!(e.wet_blocks, 1);
    assert_eq!(e.radiators, (2, 2));
    assert_eq!(e.wet_radiators, 3);
    let want = exchange::WATERLOGGED + 2.0 * 375.0 + exchange::IN_AIR + exchange::IRON_RADIATOR;
    assert!((e.power - want).abs() < 1e-9, "{}", e.power);
}

/// The engine plant's exhaust up into exchangers from (3,5,0), with or
/// without a pipe between them, to a drain.
fn exhaust_line(w: &mut Works, piped: bool) -> (Pos, Pos, Pos) {
    engine_plant(w, 2);
    pipe(w, p(3, 4, 0), &[Dir::Down, Dir::Up]);
    let a = p(3, 5, 0);
    w.insert(a, Spec::new(Kind::Exchanger).with_dir(Dir::Up), None);
    let mut y = 6;
    if piped {
        pipe(w, p(3, 6, 0), &[Dir::Down, Dir::Up]);
        y = 7;
    }
    let b = p(3, y, 0);
    w.insert(b, Spec::new(Kind::Exchanger).with_dir(Dir::Up), None);
    let out = p(3, y + 1, 0);
    pipe(w, out, &[Dir::Down, Dir::Up]);
    w.insert(
        p(3, y + 2, 0),
        Spec::new(Kind::Drain).with_dir(Dir::Down),
        None,
    );
    (a, b, out)
}

#[test]
fn two_exchangers_outlet_to_inlet_are_a_bank_that_converts_once() {
    let world = World::default();
    let mut w = Works::new();
    let (a, b, out) = exhaust_line(&mut w, false);
    run_engine(&mut w, &world, 10.0, 60.0);
    let e = w.exchanger_info(b).unwrap();
    assert_eq!(e.blocks, 2);
    assert_eq!(w.exchanger_info(a), Some(e));
    assert_eq!(e.inlet, Some(Content::Exhaust));
    assert!(e.took > 0.0);
    // Exhaust to hot water only: the spare power doesn't cool it further.
    assert_eq!(w.content_at(out), Some(Content::HotWater));
}

#[test]
fn two_banks_with_a_pipe_between_give_two_stages() {
    let world = World::default();
    let mut w = Works::new();
    let (a, b, out) = exhaust_line(&mut w, true);
    run_engine(&mut w, &world, 10.0, 60.0);
    assert_eq!(w.exchanger_info(a).unwrap().blocks, 1);
    assert_eq!(w.exchanger_info(b).unwrap().inlet, Some(Content::HotWater));
    assert_eq!(w.content_at(out), Some(Content::Water));
}

#[test]
fn banks_in_parallel_split_by_capacity() {
    let world = World::default();
    let mut w = Works::new();
    // A hot water source west of a tee; a bank of 1 north of it, a bank of
    // 3 south, each to a creative drain.
    hot_source(&mut w, p(-1, 0, 0), 100.0);
    pipe(&mut w, p(0, 0, 0), &[Dir::West, Dir::North, Dir::South]);
    let one = p(0, 0, -1);
    w.insert(one, Spec::new(Kind::Exchanger).with_dir(Dir::North), None);
    w.insert(p(0, 0, -2), Spec::new(Kind::Void), None);
    for z in 1..=3 {
        w.insert(
            p(0, 0, z),
            Spec::new(Kind::Exchanger).with_dir(Dir::South),
            None,
        );
    }
    w.insert(p(0, 0, 4), Spec::new(Kind::Void), None);
    run(&mut w, &world, 5.0);
    let small = w.exchanger_info(one).unwrap();
    let big = w.exchanger_info(p(0, 0, 2)).unwrap();
    assert_eq!((small.blocks, big.blocks), (1, 3));
    assert!(
        small.took > 0.0 && big.took > small.took,
        "{} {}",
        small.took,
        big.took
    );
    assert!((small.took + big.took - 100.0).abs() < 1e-6);
}

#[test]
fn a_leaking_block_in_a_bank_drips_from_its_intake() {
    let world = World::default();
    let mut w = Works::new();
    let blocks = bank(&mut w, 3, 1000.0);
    let mut s = w.parts[&blocks[1]].spec;
    s.rust = Stage::Leaking;
    w.update(blocks[1], s);
    run(&mut w, &world, 2.0);
    let (c, f) = w.leak_at(blocks[1]).unwrap();
    assert_eq!(c, Content::HotWater);
    assert!((f - LEAK_RATE).abs() < 1e-6, "{f}");
    let e = w.exchanger_info(blocks[0]).unwrap();
    let (_, gave) = w.void_flow(p(0, 4, 0)).unwrap();
    assert!(
        (gave - (e.took - LEAK_RATE)).abs() < 1e-6,
        "{gave} {}",
        e.took
    );
}

#[test]
fn mixed_domes_add_up() {
    let world = World::default();
    let mut w = Works::new();
    boiler(&mut w, ShellKind::IronBoiler);
    w.insert(p(0, 2, 0), Spec::new(Kind::Dome { iron: true }), None);
    w.insert(p(1, 2, 0), Spec::new(Kind::Dome { iron: true }), None);
    w.insert(p(0, 2, 1), Spec::new(Kind::Dome { iron: false }), None);
    w.step(&world);
    let s = w.shell_info(p(0, 0, 0)).unwrap();
    assert_eq!((s.domes, s.iron_domes), (3, 2));
    assert!((s.dome_flow - 500.0).abs() < 1e-9);
}

#[test]
fn the_iron_dome_rusts_and_leaks_steam() {
    use crate::sim::rust::Leak;
    assert_eq!(Kind::Dome { iron: true }.leak(), Some(Leak::Steam));
    assert_eq!(Kind::Dome { iron: false }.leak(), None);
    let world = World::default();
    let mut w = Works::new();
    engine_plant(&mut w, 2);
    let mut s = Spec::new(Kind::Dome { iron: true });
    s.rust = Stage::Leaking;
    w.update(p(0, 2, 0), s);
    run_engine(&mut w, &world, 10.0, 30.0);
    let (n, total) = w.net_leaks(p(0, 0, 0));
    assert_eq!(n, 1);
    assert!((total - LEAK_RATE).abs() < 1e-6);
    // It keeps its throughput.
    assert!((w.shell_info(p(0, 0, 0)).unwrap().dome_flow - 200.0).abs() < 1e-9);
}

// ---- 0.6.1: the damper as a firebox's air door (regulation spec 4.1) --------

/// The boiler on four fireboxes' heat and a damper on the firebox's west
/// face at `set` bar; with `line`, a dome and a pipe from the damper's port
/// up the boiler's side to it (without, the boiler is sealed).
fn air_door(w: &mut Works, set: f64, line: bool) -> Pos {
    boiler(w, ShellKind::IronBoiler);
    fireboxes(w, 4);
    if line {
        w.insert(p(0, 2, 0), Spec::new(Kind::Dome { iron: true }), None);
        pipe(w, p(-1, 0, 0), &[Dir::Down, Dir::Up]);
        pipe(w, p(-1, 1, 0), &[Dir::Down, Dir::Up]);
        pipe(w, p(-1, 2, 0), &[Dir::Down, Dir::East]);
    }
    let d = p(-1, -1, 0);
    let mut s = Spec::new(Kind::Damper).with_dir(Dir::West);
    s.set = set;
    w.insert(d, s, None);
    d
}

fn run_full(w: &mut Works, world: &World, seconds: f64) {
    for _ in 0..(seconds / DT) as usize {
        w.step(world);
        top_up(w);
    }
}

#[test]
fn an_air_door_with_a_pressure_line_holds_the_boiler_at_its_set_pressure() {
    let world = World::default();
    let mut w = Works::new();
    let d = air_door(&mut w, 2.0, true);
    run_full(&mut w, &world, 600.0);
    let bar = pressure(&w, p(0, 0, 0));
    assert!(bar > 1.0 && bar < 2.1, "bar {bar}");
    let info = w.damper_info(d).unwrap();
    assert_eq!(info.on, info::DamperOn::Firebox);
    assert!(info.line);
    assert!(
        (info.bar.unwrap() - bar).abs() < 0.05,
        "reads {:?}",
        info.bar
    );
    assert!(info.opening < 0.5, "opening {}", info.opening);
    // The firebox burns at its air door's opening.
    let f = w.fire(p(0, -1, 0)).unwrap();
    assert!((f.damper - info.opening).abs() < 1e-9);
    assert!(w.burn_factor(p(0, -1, 0)) < 0.5);
}

#[test]
fn an_air_door_with_no_line_stays_open() {
    let world = World::default();
    let mut w = Works::new();
    let d = air_door(&mut w, 2.0, false);
    run_full(&mut w, &world, 10.0);
    let info = w.damper_info(d).unwrap();
    assert_eq!(info.on, info::DamperOn::Firebox);
    assert!(!info.line);
    assert_eq!(info.bar, None);
    assert_eq!(info.opening, 1.0);
    assert_eq!(w.fire(p(0, -1, 0)).unwrap().damper, 1.0);
    // Unthrottled, the fire gives its full heat.
    assert!(w.shells[0].heat > 0.0);
}

#[test]
fn redstone_shuts_an_air_door_with_no_line() {
    let world = World::default();
    let mut w = Works::new();
    let d = air_door(&mut w, 8.0, false);
    let mut s = w.parts[&d].spec;
    s.powered = true;
    w.update(d, s);
    run_full(&mut w, &world, 5.0);
    assert!(w.damper_info(d).unwrap().opening < 1e-9);
    assert_eq!(w.burn_factor(p(0, -1, 0)), 0.0);
}

#[test]
fn a_damper_on_a_boiler_or_on_top_of_a_firebox_does_nothing() {
    let world = World::default();
    let mut w = Works::new();
    boiler(&mut w, ShellKind::IronBoiler);
    fireboxes(&mut w, 4);
    let on_boiler = p(-1, 0, 0);
    let mut s = Spec::new(Kind::Damper).with_dir(Dir::West);
    s.powered = true;
    w.insert(on_boiler, s, None);
    w.step(&world);
    assert_eq!(
        w.damper_info(on_boiler).unwrap().on,
        info::DamperOn::Nothing
    );
    assert!(w.fireboxes[0].dampers.is_empty());
    assert_eq!(w.fire(p(0, -1, 0)).unwrap().damper, 1.0);
}

#[test]
fn the_pressure_line_ties_the_damper_into_the_firebox_plant() {
    let world = World::default();
    let mut w = Works::new();
    let d = air_door(&mut w, 2.0, true);
    w.step(&world);
    assert_eq!(w.plant_of(d), w.plant_of(p(0, -1, 0)));
    assert_eq!(w.plant_of(p(-1, 1, 0)), w.plant_of(p(0, -1, 0)));
}

#[test]
fn a_pressure_line_joined_to_the_boiler_side_keeps_it_fed() {
    let world = World::default();
    let mut w = Works::new();
    let d = air_door(&mut w, 3.0, true);
    // The line's pipes also joined to the boiler's west face, as placing
    // them beside it does in game.
    pipe(&mut w, p(-1, 0, 0), &[Dir::Down, Dir::Up, Dir::East]);
    pipe(&mut w, p(-1, 1, 0), &[Dir::Down, Dir::Up, Dir::East]);
    let mut src = Spec::new(Kind::Source);
    src.fluid = Some(Content::Water);
    src.amount = 500.0;
    w.insert(p(2, 0, 0), src, None);
    for _ in 0..(120.0 / DT) as usize {
        w.step(&world);
    }
    let s = &w.shells[0];
    assert!(!s.damaged, "burst");
    assert!(s.water > 0.2 * s.water_capacity(), "water {}", s.water);
    let bar = w.damper_info(d).unwrap().bar.unwrap();
    assert!(bar > 2.0 && bar < 3.1, "reads {bar}");
}
