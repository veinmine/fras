//! `/fras scenario <name>`: ready-made setups for testing, built east of
//! where the command runs (logistics 12, machines 10).
//!
//! - `ore_line`: the 0.4 reference ore line on creative engines at 64 RPM,
//!   its belts at eye level: a chest of raw ore, a hopper, a belt through
//!   an inline grinder and a washer into a three-block trommel, and chests
//!   under the trommel's three outlets.
//! - `test_engine`: a single-cylinder steam engine on a creative steam
//!   source at 4 bar, driving a load bank of 32 Nm through an iron shaft.
//! - `boiler_house`: boilers spec 12, criterion 1: a 2×2×4 iron barrel on a
//!   2×2×1 firebox full of coal with a chimney beside it, fed by a creative
//!   water source, its dome piped to two twin engines on load banks, two
//!   more domes with emergency valves at 5.5 bar.
//!
//! Blocks are set with commands (exact states, no placement rules), then
//! the creative blocks get their settings.

use mod_api::{LevelRef, ServerHost};

use super::blocks;
use super::server::{self, Dim};
use crate::sim::geom::Pos;

pub const NAMES: [&str; 3] = ["ore_line", "test_engine", "boiler_house"];

const BELT: &str = "fras:conveyor_belt[facing=east]";
const ENGINE: &str = "fras:creative_engine[facing=south]";

/// The ore line's blocks, relative to its origin: belts and machine tops
/// at y 0, drives at y -1 (machines spec 2.3, 10).
const ORE_LINE: &[([i32; 3], &str)] = &[
    // Feed: chest → hopper → belt 1 (x 0..4) → inline grinder (x 5).
    ([0, 2, 0], "minecraft:chest"),
    ([0, 1, 0], "minecraft:hopper[facing=down]"),
    ([0, 0, 0], BELT),
    ([1, 0, 0], BELT),
    ([2, 0, 0], BELT),
    ([3, 0, 0], BELT),
    ([4, 0, 0], BELT),
    ([2, 0, -1], ENGINE),
    (
        [5, -1, 0],
        "fras:inline_grinder[facing=east,half=lower,socket=north]",
    ),
    (
        [5, 0, 0],
        "fras:inline_grinder[facing=east,half=upper,socket=down]",
    ),
    ([5, -1, -1], ENGINE),
    // Belt 2 (x 6..7) → washer (x 8), water piped into its top's south side.
    ([6, 0, 0], BELT),
    ([7, 0, 0], BELT),
    ([6, 0, -1], ENGINE),
    (
        [8, -1, 0],
        "fras:washer[facing=east,half=lower,socket=north]",
    ),
    ([8, 0, 0], "fras:washer[facing=east,half=upper,socket=down]"),
    ([8, -1, -1], ENGINE),
    ([8, 0, 1], "fras:copper_pipe[north=true,south=true]"),
    ([8, 0, 2], "fras:creative_water_source"),
    // Belt 3 (x 9..10) → the trommel's west end (x 11..13), its outlets
    // into chests; it forms and takes its socket by itself.
    ([9, 0, 0], BELT),
    ([10, 0, 0], BELT),
    ([9, 0, -1], ENGINE),
    ([11, 0, 0], "fras:trommel[axis=x,part=none,socket=none]"),
    ([12, 0, 0], "fras:trommel[axis=x,part=none,socket=none]"),
    ([13, 0, 0], "fras:trommel[axis=x,part=none,socket=none]"),
    ([12, 0, -1], ENGINE),
    ([11, -1, 0], "minecraft:chest"),
    ([12, -1, 0], "minecraft:chest"),
    ([13, -1, 0], "minecraft:chest"),
];

/// The ore line's engines: where, RPM, reversed. Positive rotation about
/// +z runs an east-heading belt west (`belt::drive_sign`), so the belt
/// drives turn the other way.
const ORE_LINE_ENGINES: [([i32; 3], f64, bool); 6] = [
    ([2, 0, -1], 64.0, true),
    ([6, 0, -1], 64.0, true),
    ([9, 0, -1], 64.0, true),
    ([5, -1, -1], 64.0, false),
    ([8, -1, -1], 64.0, false),
    ([12, 0, -1], 64.0, false),
];

fn run(host: &mut dyn ServerHost, dim: Dim, line: &str) -> bool {
    host.commands()
        .run_command(&format!("execute in {dim} run {line}"))
}

fn set(host: &mut dyn ServerHost, dim: Dim, o: Pos, x: i32, y: i32, z: i32, block: &str) {
    let p = Pos::new(o.x + x, o.y + y, o.z + z);
    run(
        host,
        dim,
        &format!("setblock {} {} {} {block}", p.x, p.y, p.z),
    );
}

fn setting(host: &mut dyn ServerHost, level: LevelRef, o: Pos, at: [i32; 3], key: &str, v: f64) {
    let p = Pos::new(o.x + at[0], o.y + at[1], o.z + at[2]);
    let mut c = mod_api::Compound::new();
    blocks::put_f64(&mut c, key, v);
    server::merge(host, level, p, c);
}

/// Build a scenario with its origin at `at`; a line saying what was built.
pub fn build(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dim: Dim,
    name: &str,
    at: Pos,
) -> Result<String, String> {
    match name {
        "ore_line" => Ok(ore_line(host, level, dim, at)),
        "test_engine" => Ok(test_engine(host, level, dim, at)),
        "boiler_house" => Ok(boiler_house(host, level, dim, at)),
        _ => Err(format!("scenarios: {}", NAMES.join(", "))),
    }
}

fn clear(host: &mut dyn ServerHost, dim: Dim, o: Pos, from: [i32; 3], to: [i32; 3]) {
    run(
        host,
        dim,
        &format!(
            "fill {} {} {} {} {} {} minecraft:air",
            o.x + from[0],
            o.y + from[1],
            o.z + from[2],
            o.x + to[0],
            o.y + to[1],
            o.z + to[2]
        ),
    );
}

/// The reference ore line (machines spec 10), shortened: every machine and
/// belt on its own creative engine at 64 RPM, so the line runs at the
/// spec's speed whatever the engines' load.
fn ore_line(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, at: Pos) -> String {
    // Origin two blocks east, one up: the belts at eye level, the drives
    // and outlet chests on the floor.
    let o = Pos::new(at.x + 2, at.y + 1, at.z);
    clear(host, dim, o, [-1, -1, -2], [15, 3, 2]);
    run(
        host,
        dim,
        &format!(
            "fill {} {} {} {} {} {} minecraft:stone",
            o.x - 1,
            o.y - 2,
            o.z - 2,
            o.x + 15,
            o.y - 2,
            o.z + 2
        ),
    );
    for (at, block) in ORE_LINE {
        set(host, dim, o, at[0], at[1], at[2], block);
    }
    for (at, rpm, rev) in ORE_LINE_ENGINES {
        setting(host, level, o, at, "c_rpm", rpm);
        let p = Pos::new(o.x + at[0], o.y + at[1], o.z + at[2]);
        let mut c = mod_api::Compound::new();
        blocks::put_bool(&mut c, "c_rev", rev);
        server::merge(host, level, p, c);
    }
    run(
        host,
        dim,
        &format!(
            "item replace block {} {} {} container.0 with minecraft:raw_iron 64",
            o.x,
            o.y + 2,
            o.z
        ),
    );
    run(
        host,
        dim,
        &format!(
            "item replace block {} {} {} container.1 with minecraft:raw_copper 64",
            o.x,
            o.y + 2,
            o.z
        ),
    );
    format!(
        "fras: ore_line built from {} {} {} east to x {}: chest of raw ore at {} {} {}; \
         fines chest {} {} {}, mediums {} {} {}, oversize {} {} {}. \
         Try /fras run 1200 then /fras report.",
        o.x,
        o.y - 2,
        o.z,
        o.x + 13,
        o.x,
        o.y + 2,
        o.z,
        o.x + 11,
        o.y - 1,
        o.z,
        o.x + 12,
        o.y - 1,
        o.z,
        o.x + 13,
        o.y - 1,
        o.z
    )
}

/// A single-cylinder engine on 4 bar steam driving 32 Nm (steam spec 9:
/// 64 Nm stall and 128 RPM top at 4 bar, so 64 RPM on the load alone; the
/// shaft and tachometer's friction, about 2 Nm, bring it to about 60).
fn test_engine(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, at: Pos) -> String {
    // The flywheel's hub at o, its plane north-south (axis x).
    let o = Pos::new(at.x + 3, at.y + 2, at.z);
    clear(host, dim, o, [-2, -2, -2], [6, 2, 5]);
    set(host, dim, o, 0, 0, 0, "fras:flywheel[axis=x]");
    // The cylinder two blocks south of the hub, facing it; steam from behind.
    set(host, dim, o, 0, 0, 2, "fras:steam_cylinder[facing=north]");
    set(
        host,
        dim,
        o,
        0,
        0,
        3,
        "fras:iron_pipe[north=true,south=true]",
    );
    set(host, dim, o, 0, 0, 4, "fras:creative_steam_source");
    // The shaft east of the hub to a load bank, with a tachometer on it.
    for x in 1..4 {
        set(host, dim, o, x, 0, 0, "fras:iron_shaft[axis=x]");
    }
    set(host, dim, o, 2, 1, 0, "fras:tachometer[facing=up]");
    set(host, dim, o, 4, 0, 0, "fras:load_bank[facing=west]");
    setting(host, level, o, [4, 0, 0], "c_load", 32.0);
    setting(host, level, o, [0, 0, 4], "c_bar", 4.0);
    format!(
        "fras: test_engine built: flywheel at {} {} {}, load bank (32 Nm) at {} {} {}. \
         Expect about 60 RPM: /fras dump {} {} {} part",
        o.x,
        o.y,
        o.z,
        o.x + 4,
        o.y,
        o.z,
        o.x + 1,
        o.y,
        o.z
    )
}

/// Boilers spec 12, criterion 1: a 2×2×4 iron barrel (along x) on a 2×2×1
/// firebox of coal with a chimney, two twin engines on 64 Nm load banks.
fn boiler_house(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, at: Pos) -> String {
    let o = Pos::new(at.x + 3, at.y, at.z);
    clear(host, dim, o, [-2, 0, -5], [16, 9, 5]);
    // The barrel: x 0..3, y 1..2, z 0..1; the dome on its east end.
    run(
        host,
        dim,
        &format!(
            "fill {} {} {} {} {} {} fras:iron_boiler",
            o.x,
            o.y + 1,
            o.z,
            o.x + 3,
            o.y + 2,
            o.z + 1
        ),
    );
    set(host, dim, o, 3, 3, 0, "fras:steam_dome");
    // Two more domes with emergency valves at 5.5 bar: the engines on their
    // loads don't take all 8000 kW's steam.
    for x in [1, 2] {
        set(host, dim, o, x, 3, 1, "fras:steam_dome");
        set(host, dim, o, x, 4, 1, "fras:emergency_valve[facing=down]");
        setting(host, level, o, [x, 4, 1], "set", 5.5);
    }
    // The firebox under its west half, its door west; coal in every block.
    for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        set(host, dim, o, x, 0, z, "fras:firebox[facing=west]");
        let p = Pos::new(o.x + x, o.y, o.z + z);
        run(
            host,
            dim,
            &format!(
                "item replace block {} {} {} container.0 with minecraft:coal 64",
                p.x, p.y, p.z
            ),
        );
    }
    // The chimney: a column from the firebox's south face up past the boiler.
    for y in 0..6 {
        set(host, dim, o, 0, y, 2, "fras:chimney[axis=y]");
    }
    // Water straight into the boiler's east face.
    set(host, dim, o, 4, 1, 1, "fras:creative_water_source");
    setting(host, level, o, [4, 1, 1], "c_rate", 500.0);
    // Steam: up from the dome to y 6, then rails along z ±3 to the engines.
    set(host, dim, o, 3, 4, 0, "fras:iron_pipe[down=true,up=true]");
    set(host, dim, o, 3, 5, 0, "fras:iron_pipe[down=true,up=true]");
    set(
        host,
        dim,
        o,
        3,
        6,
        0,
        "fras:iron_pipe[down=true,north=true,south=true]",
    );
    for z in [1, 2, -1, -2] {
        set(
            host,
            dim,
            o,
            3,
            6,
            z,
            "fras:iron_pipe[north=true,south=true]",
        );
    }
    set(
        host,
        dim,
        o,
        3,
        6,
        3,
        "fras:iron_pipe[north=true,east=true]",
    );
    set(
        host,
        dim,
        o,
        3,
        6,
        -3,
        "fras:iron_pipe[south=true,east=true]",
    );
    for x in 4..=12 {
        let tee = x == 8 || x == 12;
        let east = if x < 12 { ",east=true" } else { "" };
        let to_cyl = |side: &str| {
            if tee {
                format!(",{side}=true")
            } else {
                String::new()
            }
        };
        set(
            host,
            dim,
            o,
            x,
            6,
            3,
            &format!("fras:iron_pipe[west=true{east}{}]", to_cyl("north")),
        );
        set(
            host,
            dim,
            o,
            x,
            6,
            -3,
            &format!("fras:iron_pipe[west=true{east}{}]", to_cyl("south")),
        );
    }
    // Two twin engines (hubs at x 8 and 12, turning about x), each on a
    // 64 Nm load bank through an iron shaft.
    for (hx, shaft, bank, facing) in [(8, 7, 6, "east"), (12, 13, 14, "west")] {
        set(host, dim, o, hx, 6, 0, "fras:flywheel[axis=x]");
        set(host, dim, o, hx, 6, 2, "fras:steam_cylinder[facing=north]");
        set(host, dim, o, hx, 6, -2, "fras:steam_cylinder[facing=south]");
        set(host, dim, o, shaft, 6, 0, "fras:iron_shaft[axis=x]");
        set(
            host,
            dim,
            o,
            bank,
            6,
            0,
            &format!("fras:load_bank[facing={facing}]"),
        );
        setting(host, level, o, [bank, 6, 0], "c_load", 64.0);
    }
    set(host, dim, o, 3, 1, 2, "fras:pressure_gauge[facing=south]");
    format!(
        "fras: boiler_house built: boiler at {} {} {}, firebox below its west half, chimney at {} {} {}.          Check: /fras dump {} {} {} part",
        o.x,
        o.y + 1,
        o.z,
        o.x,
        o.y,
        o.z + 2,
        o.x,
        o.y,
        o.z
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::belt::{BeltBlock, chain, drive_sign};
    use crate::sim::geom::Dir;

    fn belt_at(p: Pos) -> Option<BeltBlock> {
        ORE_LINE
            .iter()
            .find(|(a, b)| *b == BELT && Pos::new(a[0], a[1], a[2]) == p)
            .map(|_| BeltBlock { heading: Dir::East })
    }

    #[test]
    fn ore_line_belts_are_three_lines_between_the_machines() {
        for (start, end) in [(0, 4), (6, 7), (9, 10)] {
            let line = chain(Pos::new(start, 0, 0), &belt_at);
            assert_eq!(line.first(), Some(&Pos::new(start, 0, 0)));
            assert_eq!(line.last(), Some(&Pos::new(end, 0, 0)));
        }
    }

    #[test]
    fn ore_line_machines_stand_on_their_drives() {
        for (a, b) in ORE_LINE {
            if b.contains("half=upper") {
                let below = ORE_LINE
                    .iter()
                    .find(|(q, _)| *q == [a[0], a[1] - 1, a[2]])
                    .map(|(_, k)| *k);
                let lower = b.replace("half=upper,socket=down", "half=lower,socket=north");
                assert_eq!(below, Some(lower.as_str()), "{b} at {a:?}");
            }
        }
    }

    #[test]
    fn ore_line_belt_drives_run_the_belts_east() {
        for (at, rpm, rev) in ORE_LINE_ENGINES {
            let drives_belt = ORE_LINE
                .iter()
                .any(|(b, k)| *k == BELT && b[0] == at[0] && b[1] == at[1] && b[2] == at[2] + 1);
            if drives_belt {
                let w = if rev { -rpm } else { rpm };
                assert!(
                    drive_sign(Dir::East) * w > 0.0,
                    "engine at {at:?} runs its belt west"
                );
            }
        }
    }
}
