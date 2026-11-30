//! The boiler house on Horizon (boilers spec 3 to 5): firebox looks and
//! shared fuel, chimney checks against the level's heightmap, smoke.
//!
//! Called from the steam layer's level tick; nothing here runs from a hook.

use std::cell::RefCell;
use std::collections::HashMap;

use mod_api::{ActiveEffect, Heightmap, HostTransaction, LevelRef, ParticleOptions, ServerHost};

use super::blocks::Block;
use super::server::{self, Dim, block_at, with_level};
use crate::sim::chimney::{self, Chimney};
use crate::sim::geom::{Axis, Dir, Pos};
use crate::sim::multi::shape::Cuboid;

/// Ticks between two chimney checks when nothing asked for one *(tune)*.
const CHIMNEY_TICKS: u64 = 40;
/// Ticks a smoke cloud takes to reach its full radius, and that radius
/// (spec 5.2) *(tune)*.
const SMOKE_TICKS: u32 = 200;
const SMOKE_RADIUS: f64 = 4.0;
/// Ticks of Darkness each refresh gives a player in the cloud.
const DARK_TICKS: i32 = 60;

/// What a firebox burns, for its chimney's smoke (spec 5.3).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FuelLook {
    /// Coal, charcoal and their blocks: black smoke.
    Coal,
    /// Wood and the rest: grey smoke.
    Wood,
    /// Lava: none.
    Lava,
}

impl FuelLook {
    pub fn of(id: &str) -> FuelLook {
        match id {
            "minecraft:lava_bucket" => FuelLook::Lava,
            "minecraft:coal" | "minecraft:charcoal" | "minecraft:coal_block" => FuelLook::Coal,
            _ => FuelLook::Wood,
        }
    }
}

/// Every tick: fuel moves to the holders that need it; chimneys are checked
/// now and then; smoke every 5 ticks.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, ticks: u64) {
    refuel(host, level, dim);
    chimneys(host, level, dim, ticks);
    if ticks.is_multiple_of(5) {
        smoke(host, level, dim, ticks);
    }
}

/// Tell firebox blocks their door face, whether they draw the door, and the
/// glow of their fire (after a rebuild).
pub fn looks(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    let looks = with_level(dim, |l| {
        let w = &mut l.steam.works;
        let looks = w.take_fire_looks();
        looks
            .into_iter()
            .map(|(q, face, door)| {
                let holder = w.firebox_holder(q);
                let lit = door && l.steam.fires.get(&holder).is_some_and(|f| f.0 > 0);
                let banked = lit && l.steam.banked_known.get(&holder) == Some(&true);
                (q, face, door, lit, banked)
            })
            .collect::<Vec<_>>()
    });
    for (q, face, door, lit, banked) in looks {
        if block_at(&*host, level, q) != Some(Block::Firebox) {
            continue;
        }
        let b = |v: bool| if v { "true" } else { "false" };
        super::world::set_properties(
            host,
            level,
            q,
            &[
                ("facing", face.name()),
                ("door", b(door)),
                ("lit", b(lit)),
                ("banked", b(banked)),
            ],
        );
    }
}

/// Holders with nothing to burn in their own slot: swap in the first
/// member's fuel (an empty bucket goes back the other way).
fn refuel(host: &mut dyn ServerHost, level: LevelRef, dim: Dim) {
    let wanted = with_level(dim, |l| std::mem::take(&mut l.steam.refuel));
    for holder in wanted {
        let members = with_level(dim, |l| {
            l.steam
                .works
                .firebox_at(holder)
                .filter(|f| f.holder() == holder)
                .map(|f| f.cuboid.positions())
                .unwrap_or_default()
        });
        if members.len() < 2 {
            continue;
        }
        let Some(own) = host.block_entity(level, holder.to_array()) else {
            continue;
        };
        let own_stack = own.item_slot(&*host, 0).ok().flatten();
        if own_stack
            .as_ref()
            .is_some_and(|s| host.item_burn_time(s.item()).unwrap_or(0) > 0)
        {
            continue;
        }
        for m in members.into_iter().filter(|q| *q != holder) {
            let Some(e) = host.block_entity(level, m.to_array()) else {
                continue;
            };
            let Ok(Some(stack)) = e.item_slot(&*host, 0) else {
                continue;
            };
            if host.item_burn_time(stack.item()).unwrap_or(0) <= 0 {
                continue;
            }
            let back = own_stack.clone();
            let _: Result<bool, ()> = host.transaction(|host, tx| {
                let a = own
                    .set_item_slot(host, tx, 0, Some(stack.clone()))
                    .unwrap_or(false);
                let b = a && e.set_item_slot(host, tx, 0, back.clone()).unwrap_or(false);
                if a && b { Ok(true) } else { Err(()) }
            });
            break;
        }
    }
}

/// The chimney block at a position: its axis.
fn chimney_axis(host: &dyn mod_api::Host, level: LevelRef, pos: Pos) -> Option<Axis> {
    if block_at(host, level, pos) != Some(Block::Chimney) {
        return None;
    }
    Some(
        server::property(host, level, pos, "axis")
            .as_deref()
            .and_then(Axis::from_name)
            .unwrap_or(Axis::Y),
    )
}

/// Find every firebox's chimney: when one changed, after a rebuild, and
/// every 2 s for blocks put on a chimney's top (spec 5.5).
fn chimneys(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, ticks: u64) {
    let (due, fires) = with_level(dim, |l| {
        let rebuilds = l.steam.works.rebuilds;
        let due = l.steam.chimney_check
            || l.steam.chimney_rebuilds != rebuilds
            || ticks.is_multiple_of(CHIMNEY_TICKS);
        if due {
            l.steam.chimney_check = false;
            l.steam.chimney_rebuilds = rebuilds;
        }
        (
            due,
            if due {
                l.steam.works.fireboxes()
            } else {
                vec![]
            },
        )
    });
    if !due {
        return;
    }
    let heights: RefCell<HashMap<(i32, i32), Option<i32>>> = RefCell::new(HashMap::new());
    let found: Vec<(Cuboid, Chimney)> = fires
        .into_iter()
        .map(|(_, cube, door)| {
            let piece = |q: Pos| chimney_axis(&*host, level, q);
            // Open: the column's height by the motion-blocking heightmap is
            // just above it (the chimney block itself blocks motion). A
            // column not loaded counts as open.
            let open = |q: Pos| {
                let h = *heights.borrow_mut().entry((q.x, q.z)).or_insert_with(|| {
                    host.surface_heights(dim, &[(q.x, q.z)], Heightmap::MotionBlocking)
                        .ok()
                        .and_then(|v| v.first().copied().flatten())
                });
                h.is_none_or(|h| h <= q.y + 1)
            };
            (cube, chimney::find(&cube, door, &piece, &open))
        })
        .collect();
    with_level(dim, |l| {
        for (cube, c) in found {
            l.steam.works.set_chimney(cube, c);
        }
        l.steam.works.prune_chimneys();
    });
}

fn send(
    host: &mut dyn ServerHost,
    level: LevelRef,
    key: mod_api::ParticleKey,
    at: [f64; 3],
    spread: [f64; 3],
    speed: f64,
    count: i32,
) {
    let options = ParticleOptions::simple(key);
    level.send_particles(host, &options, None, at, spread, speed, count);
}

/// The middle of a firebox's door, just outside it.
fn door_point(cube: &Cuboid, door: Dir) -> [f64; 3] {
    let doors = crate::sim::multi::firebox::door_blocks(cube, door);
    let n = doors.len().max(1) as f64;
    let mut c = [0.0; 3];
    for q in &doors {
        c[0] += q.x as f64 + 0.5;
        c[1] += q.y as f64 + 0.5;
        c[2] += q.z as f64 + 0.5;
    }
    let s = door.step();
    [
        c[0] / n + s[0] as f64 * 0.6,
        c[1] / n,
        c[2] / n + s[2] as f64 * 0.6,
    ]
}

/// Smoke: from the door and a growing cloud around a firebox with no
/// chimney (players in it can hardly see), from the top of an open one.
fn smoke(host: &mut dyn ServerHost, level: LevelRef, dim: Dim, ticks: u64) {
    let Some(keys) = super::keys() else {
        return;
    };
    let fires = with_level(dim, |l| {
        let w = &l.steam.works;
        let mut out = Vec::new();
        for (holder, cube, door) in w.fireboxes() {
            let f = w.fire(holder).unwrap_or_default();
            let smoking = f.smoking() && !w.paused(holder);
            let t = l.steam.smoke.entry(holder).or_insert(0);
            *t = if smoking {
                (*t + 5).min(SMOKE_TICKS)
            } else {
                t.saturating_sub(10)
            };
            let t = *t;
            if t == 0 {
                l.steam.smoke.remove(&holder);
            }
            let burning = f.kw > 0.0 && f.damper > 0.0;
            let top = match w.chimney(holder) {
                Some(Chimney::Open { top, .. }) if burning => Some(top),
                _ => None,
            };
            let look = l.steam.fuel_look.get(&holder).copied();
            out.push((cube, door, t, smoking, top, look, f.burn_rate()));
        }
        out
    });
    for (cube, door, t, smoking, top, look, rate) in fires {
        if t > 0 {
            let at = door_point(&cube, door);
            let radius = SMOKE_RADIUS * t as f64 / SMOKE_TICKS as f64;
            if smoking {
                send(host, level, keys.large_smoke, at, [0.2, 0.2, 0.2], 0.02, 4);
            }
            let n = (radius * radius * 2.0).round() as i32;
            if n > 0 {
                let r = radius * 0.5;
                send(host, level, keys.large_smoke, at, [r, r * 0.6, r], 0.005, n);
            }
            if ticks.is_multiple_of(20) && radius > 0.5 {
                darken(host, level, at, radius, keys.darkness);
            }
        }
        if let (Some(top), Some(look)) = (top, look) {
            let at = [top.x as f64 + 0.5, top.y as f64 + 1.1, top.z as f64 + 0.5];
            let n = (rate / 2.0).ceil().clamp(1.0, 6.0) as i32;
            match look {
                FuelLook::Coal => {
                    send(
                        host,
                        level,
                        keys.large_smoke,
                        at,
                        [0.15, 0.1, 0.15],
                        0.03,
                        n,
                    );
                }
                FuelLook::Wood => {
                    send(
                        host,
                        level,
                        keys.cosy_smoke,
                        at,
                        [0.15, 0.1, 0.15],
                        0.01,
                        n.min(2),
                    );
                }
                FuelLook::Lava => {}
            }
        }
    }
}

/// Players within `radius` of `at` get Darkness for a while (no damage).
fn darken(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    radius: f64,
    effect: mod_api::EffectKey,
) {
    let min = [at[0] - radius, at[1] - radius, at[2] - radius];
    let max = [at[0] + radius, at[1] + radius, at[2] + radius];
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return;
    };
    for e in entities {
        let is_player = e
            .kind(&*host)
            .is_some_and(|k| k.id(&*host) == "minecraft:player");
        if !is_player {
            continue;
        }
        let Some(p) = e.position(&*host) else {
            continue;
        };
        let d2 = (p[0] - at[0]).powi(2) + (p[1] + 1.0 - at[1]).powi(2) + (p[2] - at[2]).powi(2);
        if d2 > radius * radius {
            continue;
        }
        if let Some(living) = host.living(e) {
            let fx = ActiveEffect::new(effect, DARK_TICKS, 0, true, false, true);
            let _ = living.add_effect(host, &fx);
        }
    }
}
