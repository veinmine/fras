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
