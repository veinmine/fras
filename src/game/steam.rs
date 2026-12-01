//! The server's side of the steam plant (steam and heat spec 14, fluids
//! spec 11, multiblocks spec 9): one `Works` per level, fed by the plant
//! blocks' load, unload and changes; stepped every 4 ticks after the
//! rotational solve; its results written back to blocks, the rotational
//! network and the world (explosions, scalding, effects).
//!
//! As in `server`, hooks only queue work here and the level tick does it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicU8, Ordering};

use mod_api::{
    Compound, ExplosionInteraction, ExplosionSettings, Host, HostBlockStates, LevelRef,
    ParticleOptions, ServerHost, SoundSource,
};

use super::blocks::{self, Block};
use super::server::{self, Dim, GameView, block_at, with_level};
use super::world::{break_block, set_property};
use crate::sim::geom::{Axis, Dir, Pos};
use crate::sim::multi::engine as engine_geom;
use crate::sim::plant::{Event, Rot, Spec, Works};
use crate::sim::rot::Jam;
use crate::sim::steam::{STEP_TICKS, fail};

/// A scalding steam cloud left by a rupture (spec 2, 7.6).
#[derive(Clone, Debug)]
pub struct Cloud {
    pub center: [f64; 3],
    pub radius: f64,
    pub ticks: u32,
}

/// One level's steam plant and its queued work.
#[derive(Default)]
pub struct Steam {
    pub works: Works,
    /// Plant parts to read from the world again, and whether a player placed them.
    pub pending: BTreeMap<Pos, bool>,
    /// Blocks just placed: connect the pipes around them (fluids spec 3.3).
    pub connect: BTreeSet<Pos>,
    /// Pipes whose neighbours changed: a face whose neighbour is gone is
    /// disconnected, so a broken run ends closed.
    pub loose: BTreeSet<Pos>,
    /// Pumps whose water sources may have changed.
    pub pumps: BTreeSet<Pos>,
    /// Flywheels whose plane may have changed.
    pub flywheels: BTreeSet<Pos>,
    /// Redstone valves whose signal may have changed.
    pub redstone: BTreeSet<Pos>,
    /// Fireboxes whose lit state changed.
    pub lit: BTreeMap<Pos, bool>,
    /// Comparator values of gauges and sight glasses.
    pub signals: HashMap<Pos, i32>,
    pub clouds: Vec<Cloud>,
    /// Short scalding puffs: position and ticks left.
    /// The share last written to each shell block, so unchanged ones aren't
    /// written again.
    pub saved: HashMap<Pos, Compound>,
    /// Each firebox's burn countdown, total and heat (written to its block
    /// entity about once a second).
    pub fires: HashMap<Pos, (i32, i32, f64)>,
    pub puffs: Vec<(Pos, u32)>,
    // ---- 0.3 ----
    /// Parts whose settings changed in their menu (governors, dampers,
    /// emergency valves, creative blocks): read them again.
    pub settings_dirty: BTreeSet<Pos>,
    /// Rusting parts that took a random tick.
    pub rust_ticks: BTreeSet<Pos>,
    /// Positions inside an active scald area (rust spec 4: steam exposure).
    pub scalding: HashSet<Pos>,
    /// Fireboxes whose banked state changed.
    pub banked: BTreeMap<Pos, bool>,
    /// Rusting parts' counts (rust spec 5.1), written to their blocks now
    /// and then.
    pub rust_counts: HashMap<Pos, u32>,
    /// Each firebox's banked state as last set on its block.
    pub banked_known: HashMap<Pos, bool>,
    /// Each firebox's fractional burn time owed (a damped fire burns slower).
    pub burn_frac: HashMap<Pos, f64>,
    /// Grinders' cooled state as last told to the rotational network.
    pub cooled: HashMap<Pos, bool>,
    /// Dampers: the opening last sent to clients, and where it last creaked.
    pub flaps: HashMap<Pos, (f64, f64)>,
    // ---- 0.5 (boilers spec) ----
    /// Look for every firebox's chimney at the next tick.
    pub chimney_check: bool,
    /// The plant's rebuild count when the chimneys were last found.
    pub chimney_rebuilds: u64,
    /// Firebox holders whose own slot has nothing to burn: a member's fuel
    /// moves in.
    pub refuel: BTreeSet<Pos>,
    /// Each firebox's menu data, by holder, for its other blocks' screens.
    pub fire_data: HashMap<Pos, Vec<i32>>,
    /// What each firebox burns, by holder, for its chimney's smoke.
    pub fuel_look: HashMap<Pos, super::boiler_house::FuelLook>,
    /// Ticks each smoking firebox has smoked, by holder (the cloud grows).
    pub smoke: HashMap<Pos, u32>,
    // ---- 0.6 (waterworks spec 2.6) ----
    /// Bubble columns over venting waterlogged vents facing up: the vent,
    /// the blocks of water above it and the column's strength.
    pub columns: Vec<(Pos, i32, f64)>,
}

// ---- Explosion mode (spec 2, 7.5) -------------------------------------------------

/// The explosion mode: 0 full, 1 contained, 2 off. The setting lives on the
/// settings page, which only the client reads; the client copies it here
/// each tick, so the integrated server follows it. A dedicated server keeps
/// the default (full).
static EXPLOSION_MODE: AtomicU8 = AtomicU8::new(0);

pub const SETTING: &str = "explosion_mode";
pub const MODES: [&str; 3] = [
    "fras.settings.explosion.full",
    "fras.settings.explosion.contained",
    "fras.settings.explosion.off",
];

pub fn set_explosion_mode(mode: u8) {
    EXPLOSION_MODE.store(mode.min(2), Ordering::Relaxed);
}

pub fn explosion_mode() -> u8 {
    EXPLOSION_MODE.load(Ordering::Relaxed)
}

// ---- Reading the world -------------------------------------------------------------

/// A plant part's block from the level: its block, spec and saved data.
pub fn read_plant(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<(Block, Spec, Compound)> {
    let b = block_at(host, level, pos)?;
    let get = |key: &str| server::property(host, level, pos, key);
    let nbt = host
        .block_entity(level, pos.to_array())
        .and_then(|e| e.data(host))
        .unwrap_or_default();
    let spec = b.plant_spec(&get, &nbt)?;
    Some((b, spec, nbt))
}

/// Queue a plant block for reading.
pub fn queue(dim: Dim, pos: Pos, placed: bool) {
    with_level(dim, |l| {
        let e = l.steam.pending.entry(pos).or_insert(false);
        *e |= placed;
        if placed {
            l.steam.connect.insert(pos);
        }
    });
}

/// The queued work of one level, before the rotational tick.
pub fn queued(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    let (redstone, lit) = with_level(dim, |l| {
        (
            std::mem::take(&mut l.steam.redstone),
            std::mem::take(&mut l.steam.lit),
        )
    });
    for pos in redstone {
        if matches!(
            block_at(&*host, level, pos),
            Some(Block::RedstoneValve | Block::FurnaceDamper)
        ) {
            let powered = level.has_neighbor_signal(&*host, pos.to_array());
            set_property(
                host,
                level,
                pos,
                "powered",
                if powered { "true" } else { "false" },
            );
        }
    }
    let loose = with_level(dim, |l| std::mem::take(&mut l.steam.loose));
    for pos in loose {
        super::pipes::drop_loose(host, level, dim, pos);
    }
    for (pos, on) in lit {
        if block_at(&*host, level, pos) == Some(Block::Firebox) {
            set_property(host, level, pos, "lit", if on { "true" } else { "false" });
        }
    }
    let (banked, govs) = with_level(dim, |l| {
        (
            std::mem::take(&mut l.steam.banked),
            std::mem::take(&mut l.steam.settings_dirty),
        )
    });
    for (pos, on) in banked {
        if block_at(&*host, level, pos) == Some(Block::Firebox) {
            set_property(
                host,
                level,
                pos,
                "banked",
                if on { "true" } else { "false" },
            );
        }
    }
    for pos in govs {
        queue(dim, pos, false);
    }
    let (pending, connect, pumps, flywheels) = with_level(dim, |l| {
        (
            std::mem::take(&mut l.steam.pending),
            std::mem::take(&mut l.steam.connect),
            std::mem::take(&mut l.steam.pumps),
            std::mem::take(&mut l.steam.flywheels),
        )
    });
    let mut new_vents = Vec::new();
    let mut new_dampers = Vec::new();
    for (pos, placed) in pending {
        let read = read_plant(&*host, level, pos);
        if let Some((Block::EmergencyValve, spec, nbt)) = &read
            && placed
            && blocks::get_f64(nbt, "set").is_none()
        {
            new_vents.push((pos, spec.dir));
        }
        if let Some((Block::FurnaceDamper, spec, nbt)) = &read
            && placed
            && blocks::get_f64(nbt, "set").is_none()
        {
            new_dampers.push((pos, spec.dir.opposite()));
        }
        with_level(dim, |l| match read {
            None => {
                l.steam.works.remove(pos);
            }
            Some((block, spec, nbt)) => {
                let w = &mut l.steam.works;
                if w.contains(pos) {
                    w.update(pos, spec);
                } else {
                    w.insert(pos, spec, blocks::plant_saved(&nbt));
                }
                match block {
                    Block::Pump => {
                        l.steam.pumps.insert(pos);
                    }
                    Block::Flywheel => {
                        l.steam.flywheels.insert(pos);
                    }
                    _ => {}
                }
            }
        });
    }
    for pos in connect {
        super::pipes::connect_around(host, level, dim, pos);
    }
    // A new emergency valve opens half a bar under the red line of what it
    // sits on (fluids spec 6.4). Placing it dissolved the networks, so they
    // are rebuilt first: otherwise every new valve reads no red line.
    if !new_vents.is_empty() || !new_dampers.is_empty() {
        let view = GameView {
            host: &*host,
            level,
        };
        with_level(dim, |l| l.steam.works.rebuild(&view));
    }
    for (pos, facing) in new_vents {
        let red = with_level(dim, |l| l.steam.works.gauge(pos.offset(facing)).red);
        let set = crate::sim::fluid::valve::default_set((red > 0.0).then_some(red));
        let mut c = Compound::new();
        blocks::put_f64(&mut c, "set", set);
        server::merge(host, level, pos, c);
        queue(dim, pos, false);
    }
    // A new damper turns the fire down a bar under its boiler's red line
    // (regulation spec 4.2).
    for (pos, toward) in new_dampers {
        let red = with_level(dim, |l| l.steam.works.gauge(pos.offset(toward)).red);
        let set = crate::sim::steam::damper::default_set((red > 0.0).then_some(red));
        let mut c = Compound::new();
        blocks::put_f64(&mut c, "set", set);
        server::merge(host, level, pos, c);
        queue(dim, pos, false);
    }
    for pos in pumps {
        if block_at(&*host, level, pos) != Some(Block::Pump) {
            continue;
        }
        let n = pump_sources(&*host, level, pos);
        with_level(dim, |l| l.steam.works.set_pump_sources(pos, n));
    }
    for pos in flywheels {
        if let Some(blocker) = flywheel_blocker(&*host, level, pos) {
            with_level(dim, |l| l.mech.jam_part(pos, Jam::Blocked));
            let _ = blocker;
        }
    }
}

/// Water source blocks among a pump's four intake faces (fluids spec 7.2).
pub fn pump_sources(host: &dyn Host, level: LevelRef, pos: Pos) -> u32 {
    let socket = server::property(host, level, pos, "facing")
        .as_deref()
        .and_then(Dir::from_name)
        .unwrap_or(Dir::North);
    let water = |q: Pos| {
        level
            .fluid_state(host, q.to_array())
            .is_some_and(|f| f.source && f.amount > 0 && f.fluid.id(host).ends_with("water"))
    };
    let around = Dir::ALL
        .into_iter()
        .filter(|d| d.axis() != socket.axis())
        .filter(|d| water(pos.offset(*d)))
        .count() as u32;
    // A waterlogged pump holds a source itself.
    crate::sim::fluid::pump::sources(around, water(pos))
}

/// The first solid block in a flywheel's plane, if any (multiblocks spec 4.1).
pub fn flywheel_blocker(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<Pos> {
    let axis = server::property(host, level, pos, "axis")
        .as_deref()
        .and_then(Axis::from_name)
        .unwrap_or(Axis::X);
    let states = host.block_states();
    engine_geom::rim(pos, axis).into_iter().find(|q| {
        !level
            .block_state(host, q.to_array())
            .is_some_and(|s| states.replaceable(s) == Some(true))
            && level.is_loaded(host, q.to_array())
    })
}

// ---- The step ----------------------------------------------------------------------

/// Before the rotational tick: the plant's holds, drives and loads.
pub fn before_rot(dim: Dim) {
    with_level(dim, |l| {
        l.mech.set_held(l.steam.works.held_parts().clone());
        for (pos, drive) in l.steam.works.drives() {
            l.mech.set_drive(pos, drive);
        }
        for (pos, load) in l.steam.works.pump_loads() {
            l.mech.set_load(pos, load);
        }
        for (pos, load) in l.steam.works.bellows_loads() {
            l.mech.set_load(pos, load);
        }
        // A governor's spindle pulls its load while turning.
        for pos in l.steam.works.governors() {
            let turning = l.mech.speed(pos).is_some_and(|(w, _)| w.abs() > 0.5);
            let load = if turning {
                crate::sim::steam::govern::LOAD
            } else {
                0.0
            };
            l.mech.set_load(pos, load);
        }
    });
}

/// After the rotational solve, every tick: the governors' balls follow the
/// speed at their sockets (regulation spec 9).
pub fn tick_governors(dim: Dim) {
    with_level(dim, |l| {
        for pos in l.steam.works.governors() {
            let speed = match l.mech.part(pos) {
                Some(p) if p.jam.is_none() => l.mech.speed(pos).map_or(0.0, |s| s.0),
                _ => 0.0,
            };
            l.steam
                .works
                .tick_governor(pos, speed, crate::sim::rot::solve::DT);
        }
    });
}

/// After the rotational tick: every 4 ticks, the steam step and what follows.
pub fn after_rot(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, ticks: u64) {
    super::boiler_house::tick(host, level, dim, ticks);
    if ticks.is_multiple_of(10) {
        scald(host, level, dim);
    }
    clouds(host, level, dim);
    bubble_columns(host, level, dim, ticks);
    if !ticks.is_multiple_of(STEP_TICKS) {
        return;
    }
    let (events, formations, sync, saves) = {
        let view = GameView {
            host: &*host,
            level,
        };
        with_level(dim, |l| {
            for q in l.steam.works.rot_parts() {
                let part = l.mech.part(q);
                let jammed = part.is_some_and(|p| p.jam.is_some());
                let rot = match (part, l.mech.own_pause(q)) {
                    (None, _) => Rot {
                        paused: true,
                        ..Rot::default()
                    },
                    (Some(_), Some((net, paused))) => Rot {
                        omega: l.mech.speed(q).map_or(0.0, |s| s.0),
                        net: Some(net),
                        paused,
                        jammed,
                    },
                    (Some(_), None) => Rot {
                        jammed,
                        ..Rot::default()
                    },
                };
                l.steam.works.set_rot(q, rot);
            }
            l.steam.works.step(&view);
            // Each shell block saves once every 100 ticks, a 25th of them
            // per step, and only when its share changed.
            let slot = (ticks / STEP_TICKS) % SAVE_SLOTS;
            let mut saves = shell_saves(&l.steam.works, slot);
            saves.retain(|(q, c)| l.steam.saved.get(q) != Some(c));
            for (q, c) in &saves {
                l.steam.saved.insert(*q, c.clone());
            }
            (
                l.steam.works.take_events(),
                l.steam.works.take_formations(),
                l.steam.works.take_sync(),
                saves,
            )
        })
    };
    for (pos, f) in formations {
        apply_formation(host, level, dim, pos, f.map(|f| f.cuboid));
    }
    super::boiler_house::looks(host, level, dim);
    for event in events {
        apply_event(host, level, dim, event);
    }
    for pos in sync {
        let (level_, glow) = with_level(dim, |l| {
            l.steam.works.part(pos).map_or((0, false), |p| p.sent)
        });
        let mut c = Compound::new();
        blocks::put_i32(&mut c, "pwarn", level_ as i32);
        blocks::put_bool(&mut c, "glow", glow);
        server::merge(host, level, pos, c);
    }
    for (pos, fields) in saves {
        server::merge(host, level, pos, fields);
    }
    regulation_looks(host, level, dim);
    if ticks.is_multiple_of(20) {
        warnings(host, level, dim);
    }
    vent_effects(host, level, dim);
}

/// Dampers' flaps and grinders' cooling, after each step.
fn regulation_looks(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    let (flaps, cooled) = with_level(dim, |l| {
        let w = &l.steam.works;
        // A damper's opening goes to clients when it has moved by more than
        // 0.02 (they ease the flap between), and it creaks every fifth of
        // its travel (regulation spec 4.5).
        let mut flaps: Vec<(Pos, f64, bool)> = Vec::new();
        for q in w.parts_of(crate::sim::plant::Kind::Damper) {
            let Some(d) = w.damper_info(q) else {
                continue;
            };
            let h = d.opening;
            let (sent, creaked) = l.steam.flaps.get(&q).copied().unwrap_or((-1.0, h));
            let ends = (h == 0.0 || h == 1.0) && sent != h;
            if (h - sent).abs() > 0.02 || ends {
                let creak = (h - creaked).abs() >= 0.2;
                l.steam
                    .flaps
                    .insert(q, (h, if creak { h } else { creaked }));
                flaps.push((q, h, creak && sent >= 0.0));
            }
        }
        let mut cooled = Vec::new();
        for q in w.parts_of(crate::sim::plant::Kind::Grinder) {
            let c = w.cooled(q);
            if l.steam.cooled.get(&q) != Some(&c) {
                cooled.push((q, c));
            }
        }
        for (q, c) in &cooled {
            l.steam.cooled.insert(*q, *c);
        }
        (flaps, cooled)
    });
    for (pos, h, creak) in flaps {
        let mut f = Compound::new();
        blocks::put_f64(&mut f, "opening", h);
        server::merge(host, level, pos, f);
        if creak {
            sound_at(
                host,
                level,
                center(pos),
                "minecraft:block.iron_trapdoor.open",
                0.25,
                0.6,
            );
        }
    }
    for (pos, c) in cooled {
        let mut f = Compound::new();
        blocks::put_bool(&mut f, "cooled", c);
        server::merge(host, level, pos, f);
        with_level(dim, |l| {
            l.pending.insert(pos, false);
        });
    }
}

/// Steps over which the shell saves are spread (100 ticks).
const SAVE_SLOTS: u64 = 100 / STEP_TICKS;

/// The shares of the shell blocks in save slot `slot`.
fn shell_saves(works: &Works, slot: u64) -> Vec<(Pos, Compound)> {
    let mut out = Vec::new();
    for q in shell_blocks(works) {
        if save_slot(q) != slot {
            continue;
        }
        if let Some(s) = works.saved(q) {
            out.push((q, blocks::plant_fields(&s)));
        }
    }
    // Governors, dampers, exchangers and cooled grinders keep their state
    // too (regulation spec 8, cooling spec 12), in the same slots.
    use crate::sim::plant::Kind;
    for kind in [Kind::Governor, Kind::Damper, Kind::Exchanger, Kind::Grinder] {
        for q in works.parts_of(kind) {
            if save_slot(q) != slot {
                continue;
            }
            if let Some(s) = works.saved(q) {
                out.push((q, blocks::regulation_fields(&s)));
            }
        }
    }
    out
}

fn save_slot(q: Pos) -> u64 {
    let h = (q.x as i64).wrapping_mul(73_856_093)
        ^ (q.y as i64).wrapping_mul(19_349_663)
        ^ (q.z as i64).wrapping_mul(83_492_791);
    h.rem_euclid(SAVE_SLOTS as i64) as u64
}

fn shell_blocks(works: &Works) -> Vec<Pos> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for q in works.shell_positions() {
        if seen.insert(q) {
            out.push(q);
        }
    }
    out
}

/// Tell a block its multiblock (spec 4, 6.1): the formed flag, the joined
/// faces and the long axis in its state, the formation in its saved data.
fn apply_formation(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dim: Dim,
    pos: Pos,
    cuboid: Option<crate::sim::multi::shape::Cuboid>,
) {
    let Some(block) = block_at(&*host, level, pos) else {
        return;
    };
    let saved = with_level(dim, |l| l.steam.works.saved(pos));
    if let Some(s) = saved {
        server::merge(host, level, pos, blocks::plant_fields(&s));
    }
    if block == Block::SteamCylinder {
        let v = if cuboid.is_some() { "true" } else { "false" };
        set_property(host, level, pos, "formed", v);
        return;
    }
    if !block.is_shell() {
        return;
    }
    let mut props: Vec<(String, String)> = Vec::new();
    match cuboid {
        Some(c) => {
            props.push(("formed".into(), "true".into()));
            props.push(("axis".into(), c.long_axis().name().into()));
            // A flat boiler draws boxy (boilers spec 2.2).
            let flat = block
                .plant_kind()
                .is_some_and(|k| matches!(k, crate::sim::plant::Kind::Shell(s) if s.is_boiler()))
                && !c.is_round();
            props.push(("flat".into(), flat.to_string()));
            for d in Dir::ALL {
                let joined = c.contains(pos.offset(d));
                props.push((format!("joined_{}", d.name()), joined.to_string()));
            }
        }
        None => {
            props.push(("formed".into(), "false".into()));
            props.push(("flat".into(), "false".into()));
            for d in Dir::ALL {
                props.push((format!("joined_{}", d.name()), "false".into()));
            }
        }
    }
    let refs: Vec<(&str, &str)> = props
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    super::world::set_properties(host, level, pos, &refs);
}

fn center(pos: Pos) -> [f64; 3] {
    [pos.x as f64 + 0.5, pos.y as f64 + 0.5, pos.z as f64 + 0.5]
}

fn sound_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    id: &str,
    volume: f32,
    pitch: f32,
) {
    level.play_sound(host, id, at, SoundSource::Blocks, volume, pitch);
}

fn puff_particles(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    spread: f64,
    count: i32,
    speed: f64,
) {
    let Some(keys) = super::keys() else {
        return;
    };
    let options = ParticleOptions::simple(keys.cloud);
    level.send_particles(
        host,
        &options,
        None,
        at,
        [spread, spread, spread],
        speed,
        count,
    );
}

fn random() -> f64 {
    use std::sync::atomic::AtomicU64;
    static STATE: AtomicU64 = AtomicU64::new(0x2545_F491_4F6C_DD1D);
    let mut x = STATE.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    STATE.store(x, Ordering::Relaxed);
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// What the plant reported this step.
fn apply_event(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, event: Event) {
    match event {
        Event::Rupture {
            kind,
            blocks: shell,
            center: at,
            power,
            cloud,
            dry,
        } => {
            let mode = explosion_mode();
            // One line per rupture in the game log, so a lost boiler can be
            // explained afterwards.
            eprintln!(
                "[fras] {kind:?} of {} blocks ruptured at {:.0} {:.0} {:.0}: {}, power {power:.2}",
                shell.len(),
                at[0],
                at[1],
                at[2],
                if dry { "dry" } else { "overpressure" },
            );
            sound_at(
                host,
                level,
                at,
                "minecraft:entity.generic.explode",
                2.0,
                0.7,
            );
            puff_particles(host, level, at, cloud * 0.5, 120, 0.15);
            if mode == 2 {
                // Off: every block goes into the damaged state.
                for q in &shell {
                    set_property(host, level, *q, "damaged", "true");
                }
            } else {
                // The multiblock's own blocks go, dropping with the
                // vanilla explosion chance.
                // Its domes, gauges and sight glasses count as the boiler's
                // (multiblocks spec 3.2): they go with it.
                let mut parts = shell.clone();
                for q in &shell {
                    for d in Dir::ALL {
                        let r = q.offset(d);
                        let attached = match block_at(&*host, level, r) {
                            Some(Block::SteamDome | Block::IronSteamDome) => d == Dir::Up,
                            Some(Block::PressureGauge | Block::SightGlass) => {
                                server::property(&*host, level, r, "facing").as_deref()
                                    == Some(d.name())
                            }
                            _ => false,
                        };
                        if attached && !parts.contains(&r) {
                            parts.push(r);
                        }
                    }
                }
                for q in &parts {
                    let drop = random() < 1.0 / power.max(1.0);
                    let _ = level.destroy_block(host, q.to_array(), drop, None, false);
                }
                let interaction = if mode == 0 {
                    ExplosionInteraction::Block
                } else {
                    ExplosionInteraction::None
                };
                let _ = level.explode(
                    host,
                    None,
                    at,
                    power as f32,
                    false,
                    interaction,
                    ExplosionSettings::default(),
                );
            }
            with_level(dim, |l| {
                l.steam.clouds.push(Cloud {
                    center: at,
                    radius: cloud,
                    ticks: (fail::CLOUD_SECONDS * 20.0) as u32,
                })
            });
        }
        Event::Burst(pos) => {
            set_property(host, level, pos, "damaged", "true");
            sound_at(
                host,
                level,
                center(pos),
                "minecraft:block.fire.extinguish",
                1.5,
                0.6,
            );
            puff_particles(host, level, center(pos), 0.3, 30, 0.1);
        }
        Event::CylinderJam(pos) => {
            set_property(host, level, pos, "damaged", "true");
            sound_at(
                host,
                level,
                center(pos),
                "minecraft:block.anvil.land",
                0.8,
                0.8,
            );
        }
        Event::Puff(pos) => {
            sound_at(
                host,
                level,
                center(pos),
                "minecraft:block.fire.extinguish",
                1.0,
                1.0,
            );
            puff_particles(host, level, center(pos), 0.4, 25, 0.05);
            with_level(dim, |l| l.steam.puffs.push((pos, 20)));
        }
        Event::ValveOpen(pos) => {
            set_property(host, level, pos, "open", "true");
            sound_at(
                host,
                level,
                center(pos),
                "minecraft:entity.generic.extinguish_fire",
                1.2,
                1.6,
            );
        }
        Event::ValveShut(pos) => {
            set_property(host, level, pos, "open", "false");
            sound_at(
                host,
                level,
                center(pos),
                "minecraft:block.iron_trapdoor.close",
                0.6,
                1.4,
            );
        }
    }
}

// ---- Effects and scalding ------------------------------------------------------------

/// Whether a block holds water (waterlogged, or water itself).
fn water_at(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    level
        .fluid_state(host, pos.to_array())
        .is_some_and(|f| f.amount > 0 && f.fluid.id(host).ends_with("water"))
}

/// Whether a FRAS part is waterlogged.
fn waterlogged(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    server::property(host, level, pos, "waterlogged").as_deref() == Some("true")
}

/// Every tick: each bubble column lifts what is in the water above its vent
/// as soul sand's would (waterworks spec 2.6), and now and then shows its
/// bubbles rising.
fn bubble_columns(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, ticks: u64) {
    let columns = with_level(dim, |l| l.steam.columns.clone());
    for (pos, h, strength) in columns {
        // Up to the surface; the push tapers and brakes near it, so what
        // it lifts comes to rest there (no bobbing swimmer, no launched item).
        let base = pos.offset(Dir::Up);
        let min = [base.x as f64, base.y as f64, base.z as f64];
        let surface = min[1] + h as f64;
        let max = [min[0] + 1.0, surface, min[2] + 1.0];
        if let Some(entities) = level.entities_in(&*host, min, max) {
            for e in entities {
                let Some(at) = e.position(&*host) else {
                    continue;
                };
                let vy = e.velocity(&*host).map_or(0.0, |v| v[1]);
                let dy = crate::sim::bubbles::push(vy, strength, surface - at[1]);
                if dy != 0.0 {
                    let _ = e.push(host, [0.0, dy, 0.0]);
                }
            }
        }
        if ticks.is_multiple_of(5) {
            for dy in 0..h {
                let c = center(base.offset_by(Dir::Up, dy));
                particles(host, level, |k| k.bubble_up, c, 0.25, 2, 0.0);
            }
        }
    }
}

/// The outlet of a vent: the face opposite its pipe face.
fn outlet(host: &dyn Host, level: LevelRef, pos: Pos) -> Dir {
    server::property(host, level, pos, "facing")
        .as_deref()
        .and_then(Dir::from_name)
        .unwrap_or(Dir::Down)
        .opposite()
}

/// Steam from open vents, burst parts and running cylinders.
fn vent_effects(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    let (vents, exhausts) = with_level(dim, |l| (l.steam.works.vents(), l.steam.works.exhausts()));
    let mut columns = Vec::new();
    for (pos, v) in vents {
        let is_vent = matches!(
            block_at(&*host, level, pos),
            Some(Block::SteamRelease | Block::EmergencyValve)
        );
        // Underwater a vent bubbles instead of puffing, and facing up it
        // makes a bubble column (waterworks spec 2.6).
        if is_vent && v.rate > 1.0 && waterlogged(&*host, level, pos) {
            let out = outlet(&*host, level, pos);
            let at = center(pos.offset(out));
            particles(
                host,
                level,
                |k| k.bubble,
                at,
                0.2,
                (v.rate / 10.0).ceil() as i32,
                0.05,
            );
            if random() < 0.2 {
                sound_at(
                    host,
                    level,
                    at,
                    "minecraft:block.bubble_column.upwards_ambient",
                    0.5,
                    1.0,
                );
            }
            if out == Dir::Up {
                let h = crate::sim::bubbles::height(|dy| {
                    water_at(&*host, level, pos.offset_by(Dir::Up, dy))
                });
                if h > 0 {
                    columns.push((pos, h, crate::sim::bubbles::strength(v.rate)));
                }
            }
            continue;
        }
        if v.rate > 1.0 {
            let (at, spread) = if is_vent {
                let d = outlet(&*host, level, pos).step();
                let c = center(pos);
                (
                    [
                        c[0] + d[0] as f64 * 0.7,
                        c[1] + d[1] as f64 * 0.7,
                        c[2] + d[2] as f64 * 0.7,
                    ],
                    0.15,
                )
            } else {
                (center(pos), 0.35)
            };
            let count = (v.rate / 10.0).ceil() as i32;
            puff_particles(host, level, at, spread, count, 0.12);
            if random() < 0.25 {
                sound_at(host, level, at, "minecraft:block.fire.extinguish", 0.4, 1.8);
            }
        } else if v.simmer && random() < 0.3 {
            puff_particles(host, level, center(pos), 0.1, 1, 0.02);
            sound_at(
                host,
                level,
                center(pos),
                "minecraft:block.lava.extinguish",
                0.2,
                2.0,
            );
        }
    }
    with_level(dim, |l| l.steam.columns = columns);
    for c in exhausts {
        if random() < 0.5 {
            let at = center(c.offset(Dir::Up));
            puff_particles(host, level, [at[0], at[1] - 0.4, at[2]], 0.1, 2, 0.04);
        }
    }
    // Leaks hiss or drip; hot drips steam (rust spec 6). Drains pour.
    let (leaks, drains) = with_level(dim, |l| (l.steam.works.leaks(), l.steam.works.drains()));
    for (pos, content, _) in leaks {
        let at = center(pos);
        match content {
            crate::sim::fluid::Content::Water => {
                if random() < 0.5 {
                    particles(
                        host,
                        level,
                        |k| k.drip,
                        [at[0], at[1] - 0.4, at[2]],
                        0.3,
                        1,
                        0.0,
                    );
                }
                if random() < 0.05 {
                    sound_at(
                        host,
                        level,
                        at,
                        "minecraft:block.pointed_dripstone.drip_water",
                        0.4,
                        1.0,
                    );
                }
            }
            _ => {
                puff_particles(host, level, at, 0.3, 1, 0.05);
                if content != crate::sim::fluid::Content::Steam {
                    particles(
                        host,
                        level,
                        |k| k.drip,
                        [at[0], at[1] - 0.4, at[2]],
                        0.3,
                        1,
                        0.0,
                    );
                }
                if random() < 0.1 {
                    sound_at(
                        host,
                        level,
                        at,
                        "minecraft:block.fire.extinguish",
                        0.15,
                        2.0,
                    );
                }
            }
        }
    }
    for (pos, content, flow) in drains {
        let facing = server::property(&*host, level, pos, "facing")
            .as_deref()
            .and_then(Dir::from_name)
            .unwrap_or(Dir::North);
        let out = center(pos.offset(facing.opposite()));
        let n = (flow / 20.0).ceil() as i32;
        if waterlogged(&*host, level, pos) {
            // An underwater outfall: bubbles, not drips or steam.
            if content == crate::sim::fluid::Content::HotWater {
                particles(host, level, |k| k.bubble, out, 0.2, n, 0.05);
            }
        } else {
            particles(host, level, |k| k.drip, out, 0.2, n, 0.0);
            if content == crate::sim::fluid::Content::HotWater {
                puff_particles(host, level, out, 0.2, 1, 0.03);
            }
        }
        if random() < 0.05 {
            sound_at(host, level, out, "minecraft:block.water.ambient", 0.3, 1.2);
        }
    }
}

/// Hiss, shake and glow for multiblocks near or over their rating (spec 2, 7.1, 7.4).
fn warnings(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    let warned: Vec<(Pos, (u8, bool))> = with_level(dim, |l| {
        l.steam
            .works
            .shell_positions()
            .into_iter()
            .filter_map(|q| l.steam.works.part(q).map(|p| (q, p.sent)))
            .filter(|(_, s)| s.0 > 0 || s.1)
            .collect()
    });
    // Sounds once per multiblock or so (every fourth block); particles on
    // every warning block, so the whole shell shows it (multiblocks spec 6.1).
    for (i, (pos, (w, glow))) in warned.into_iter().enumerate() {
        let c = center(pos);
        if w > 0 {
            // Hissing wisps from the seams, more as the timer runs.
            particles(host, level, |k| k.wisp, c, 0.45, 2 * w as i32, 0.02);
            if w >= 2 {
                puff_particles(host, level, c, 0.5, 2 * w as i32, 0.05);
            }
        }
        if glow {
            // A dry, hot shell spits embers.
            particles(host, level, |k| k.ember, c, 0.4, 2, 0.0);
        }
        if i % 4 != 0 {
            continue;
        }
        if w > 0 {
            sound_at(
                host,
                level,
                c,
                "minecraft:block.fire.extinguish",
                0.2 + 0.2 * w as f32,
                1.2 + 0.25 * w as f32,
            );
        }
        if glow {
            sound_at(host, level, c, "minecraft:block.chain.hit", 0.4, 0.5);
        }
    }
}

fn particles(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: impl Fn(&super::Keys) -> mod_api::ParticleKey,
    at: [f64; 3],
    spread: f64,
    count: i32,
    speed: f64,
) {
    let Some(keys) = super::keys() else {
        return;
    };
    let options = ParticleOptions::simple(kind(keys));
    level.send_particles(
        host,
        &options,
        None,
        at,
        [spread, spread, spread],
        speed,
        count,
    );
}

/// Scald damage per 10 ticks (2 per second, spec 2, 8).
const SCALD: f32 = 1.0;
/// Hot pipes burn like a magma block: 1 damage a hit (at 0.5 a hit the
/// regeneration of a fed player cancelled it out).
const HOT_PIPE: f32 = 1.0;

fn hurt_in(host: &mut dyn ServerHost, level: LevelRef, min: [f64; 3], max: [f64; 3], amount: f32) {
    SCALD_BOXES.with(|b| b.borrow_mut().push((min, max)));
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return;
    };
    for e in entities {
        let _ = e.hurt(host, "fras:scald", amount, None, None);
    }
}

fn block_box(pos: Pos, grow: f64) -> ([f64; 3], [f64; 3]) {
    (
        [
            pos.x as f64 - grow,
            pos.y as f64 - grow,
            pos.z as f64 - grow,
        ],
        [
            pos.x as f64 + 1.0 + grow,
            pos.y as f64 + 1.0 + grow,
            pos.z as f64 + 1.0 + grow,
        ],
    )
}

thread_local! {
    /// The scald boxes of the current pass, for rust's steam exposure.
    static SCALD_BOXES: std::cell::RefCell<Vec<([f64; 3], [f64; 3])>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Every 10 ticks: vents, bursts, leaks, exhausts, puffs, clouds and hot
/// pipes scald; the positions in those areas expose iron to steam.
fn scald(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    SCALD_BOXES.with(|b| b.borrow_mut().clear());
    scald_areas(host, level, dim);
    let boxes = SCALD_BOXES.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let mut set = HashSet::new();
    for (min, max) in boxes {
        let lo = [
            min[0].floor() as i32,
            min[1].floor() as i32,
            min[2].floor() as i32,
        ];
        let hi = [
            max[0].ceil() as i32,
            max[1].ceil() as i32,
            max[2].ceil() as i32,
        ];
        if (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]) > 4096 {
            continue;
        }
        for x in lo[0]..hi[0] {
            for y in lo[1]..hi[1] {
                for z in lo[2]..hi[2] {
                    set.insert(Pos::new(x, y, z));
                }
            }
        }
    }
    with_level(dim, |l| l.steam.scalding = set);
}

fn scald_areas(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    let (vents, exhausts, puffs, clouds, hot, leaks) = with_level(dim, |l| {
        let w = &l.steam.works;
        (
            w.vents(),
            w.exhausts(),
            l.steam.puffs.iter().map(|p| p.0).collect::<Vec<_>>(),
            l.steam.clouds.clone(),
            w.hot_pipes(),
            w.leaks(),
        )
    });
    // Steam leaks and hot drips scald the block around them (rust spec 6).
    for (pos, content, _) in leaks {
        if content != crate::sim::fluid::Content::Water {
            let (min, max) = block_box(pos, 1.0);
            hurt_in(host, level, min, max, SCALD);
        }
    }
    for (pos, v) in vents {
        if !v.open || v.rate <= 1.0 {
            continue;
        }
        match block_at(&*host, level, pos) {
            // Underwater vents don't scald (waterworks spec 2.6).
            Some(Block::SteamRelease | Block::EmergencyValve)
                if waterlogged(&*host, level, pos) => {}
            Some(Block::SteamRelease | Block::EmergencyValve) => {
                // Two blocks out of the outlet face.
                let d = outlet(&*host, level, pos);
                let a = pos.offset(d);
                let b = pos.offset_by(d, 2);
                let (min_a, max_a) = block_box(a, 0.0);
                let (min_b, max_b) = block_box(b, 0.0);
                let min = [
                    min_a[0].min(min_b[0]),
                    min_a[1].min(min_b[1]),
                    min_a[2].min(min_b[2]),
                ];
                let max = [
                    max_a[0].max(max_b[0]),
                    max_a[1].max(max_b[1]),
                    max_a[2].max(max_b[2]),
                ];
                hurt_in(host, level, min, max, SCALD);
            }
            _ => {
                let (min, max) = block_box(pos, 1.0);
                hurt_in(host, level, min, max, SCALD);
            }
        }
    }
    for c in exhausts {
        let (min, max) = block_box(c.offset(Dir::Up), 0.0);
        hurt_in(host, level, min, max, SCALD);
    }
    for p in puffs {
        let (min, max) = block_box(p, 1.0);
        hurt_in(host, level, min, max, SCALD);
    }
    for c in clouds {
        let r = c.radius;
        let min = [c.center[0] - r, c.center[1] - r, c.center[2] - r];
        let max = [c.center[0] + r, c.center[1] + r, c.center[2] + r];
        hurt_in(host, level, min, max, SCALD);
    }
    // Hot pipes: whatever stands on one or walks into one (sneaking on top is safe).
    for net in hot {
        let set: BTreeSet<Pos> = net.iter().copied().collect();
        let (mut min, mut max) = ([f64::MAX; 3], [f64::MIN; 3]);
        for q in &net {
            let (a, b) = block_box(*q, 0.0);
            for i in 0..3 {
                min[i] = min[i].min(a[i]);
                max[i] = max[i].max(b[i]);
            }
        }
        max[1] += 1.0;
        let Some(entities) = level.entities_in(&*host, min, max) else {
            continue;
        };
        for e in entities {
            let Some(p) = e.position(&*host) else {
                continue;
            };
            let feet = Pos::new(
                p[0].floor() as i32,
                p[1].floor() as i32,
                p[2].floor() as i32,
            );
            // Standing on it: the feet rest on a pipe's top (11/16 up its
            // cell) or on the cell below. Walking into it: the body within
            // reach of a pipe core beside it, below its top.
            let below = Pos::new(feet.x, (p[1] - 0.05).floor() as i32, feet.z);
            let frac = p[1] - p[1].floor();
            let on_top = (set.contains(&feet) && frac >= 0.6) || set.contains(&below);
            let reach = |q: &Pos| {
                let dx = (p[0] - (q.x as f64 + 0.5)).abs() - 3.0 / 16.0;
                let dz = (p[2] - (q.z as f64 + 0.5)).abs() - 3.0 / 16.0;
                dx.max(0.0).hypot(dz.max(0.0)) <= 0.35
            };
            let beside = frac < 0.6
                && [feet, feet.offset(Dir::Up)]
                    .iter()
                    .flat_map(|c| {
                        Dir::ALL
                            .into_iter()
                            .filter(|d| d.axis() != Axis::Y)
                            .map(move |d| c.offset(d))
                    })
                    .chain([feet])
                    .any(|q| set.contains(&q) && reach(&q));
            if beside || (on_top && e.is_crouching(&*host) != Some(true)) {
                let _ = e.hurt(host, "fras:scald", HOT_PIPE, None, None);
            }
        }
    }
}

/// Clouds and puffs fade; clouds keep billowing.
fn clouds(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    let live = with_level(dim, |l| {
        for c in l.steam.clouds.iter_mut() {
            c.ticks = c.ticks.saturating_sub(1);
        }
        l.steam.clouds.retain(|c| c.ticks > 0);
        for p in l.steam.puffs.iter_mut() {
            p.1 = p.1.saturating_sub(1);
        }
        l.steam.puffs.retain(|p| p.1 > 0);
        l.steam.clouds.clone()
    });
    for c in live {
        if c.ticks % 4 == 0 {
            puff_particles(host, level, c.center, c.radius * 0.6, 20, 0.05);
        }
        if c.ticks.is_multiple_of(20) {
            sound_at(
                host,
                level,
                c.center,
                "minecraft:block.fire.extinguish",
                1.0,
                0.5,
            );
        }
    }
}

/// A firebox's container changed or a fuel burnt: tell the plant its heat.
pub fn set_heat(dim: Dim, pos: Pos, kw: f64) {
    with_level(dim, |l| l.steam.works.set_heat(pos, kw));
}

/// Whether a plant part is paused (a firebox doesn't burn then).
pub fn paused(dim: Dim, pos: Pos) -> bool {
    with_level(dim, |l| {
        l.steam.works.contains(pos) && l.steam.works.paused(pos)
    })
}

/// A block broken: forget it everywhere.
pub fn forget(dim: Dim, pos: Pos) {
    with_level(dim, |l| {
        l.steam.works.remove(pos);
        l.steam.signals.remove(&pos);
        l.steam.saved.remove(&pos);
        l.steam.fires.remove(&pos);
        // A grinder placed here next starts uncooled: tell the network again.
        l.steam.cooled.remove(&pos);
        l.steam.banked_known.remove(&pos);
        l.steam.rust_counts.remove(&pos);
        l.steam.fire_data.remove(&pos);
        l.steam.fuel_look.remove(&pos);
        l.steam.smoke.remove(&pos);
        l.steam.burn_frac.remove(&pos);
    });
}

/// Break a block from the plant's side (unused blocks of a rupture).
pub fn break_part(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    break_block(host, level, pos);
}
