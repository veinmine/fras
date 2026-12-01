//! Drawing the bellows' moving parts (proof of concept, art/bellows): the
//! crank turning with the shaft, the upper board rocking about its hinge, the
//! bag's pleats fanning with it and the connecting rod between the crank pin
//! and the board's lug. The frame is the block model; these four parts are
//! standalone models, drawn every frame from the shaft's angle.
//!
//! Model space (texels): the nozzle on north (-z), the shaft socket on south
//! (+z). The blockstate turns the block model to `facing` (the nozzle's
//! direction) as a dispenser's; the drawing turns the same way.

use std::sync::Mutex;

use mod_api::{BlockEntityDrawContext, ClientHost, Identifier, ModelRef, TerrainModelOptions};

use super::draw::{CENTER, track};
use crate::sim::geom::{Dir, Pos};

/// The standalone models the block entity draws.
pub const MODELS: [&str; 8] = [
    "fras:block/bellows_board",
    "fras:block/bellows_crank",
    "fras:block/bellows_rod",
    "fras:block/bellows_bag_1",
    "fras:block/bellows_bag_2",
    "fras:block/bellows_bag_3",
    "fras:block/bellows_bag_4",
    "fras:block/bellows_bag_5",
];

/// The resolved models, in `MODELS`' order, until the next resource load.
static REFS: Mutex<Option<[ModelRef; 8]>> = Mutex::new(None);

/// Look the models up (client setup and after each resource reload).
pub fn resolve(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let mut out = Vec::new();
    for id in MODELS {
        match Identifier::parse(id).map(|i| assets.model(&i)) {
            Ok(Ok(m)) => out.push(m),
            other => {
                eprintln!("[fras] bellows model {id}: {other:?}");
                *REFS.lock().unwrap_or_else(|e| e.into_inner()) = None;
                return;
            }
        }
    }
    *REFS.lock().unwrap_or_else(|e| e.into_inner()) = out.try_into().ok();
}

/// The hinge line (y, z), the board's pivot about X, at the nozzle end.
const HINGE: [f32; 2] = [4.5, 3.0];
/// The lug pin on the board as modelled (flat), relative to the hinge (y, z).
const LUG: [f32; 2] = [3.0, 9.4];
/// The board's opening at rest, degrees: the board and pleats are modelled
/// flat and drawn turned by this plus the stroke, so the closed bellows is a
/// wedge opening toward the back (B1, smithy bellows).
const REST: f32 = 22.5;
/// The crank's centre (x, y, z) and pin radius.
const CRANK: [f32; 3] = [8.0, 8.0, 14.0];
const PIN_R: f32 = 1.5;
/// The rod's plane (z): the lug pin's at rest. Its lower eye at rest is on
/// the crank pin; its length is the distance to the lug then (`rod_len`).
const ROD_Z: f32 = 10.536;
const ROD_EYE: [f32; 3] = [8.0, 6.5, ROD_Z];

/// The crank pin at crank angle `phi` (degrees, toward +x first).
fn crank_pin(phi: f32) -> [f32; 3] {
    let t = phi.to_radians();
    [
        CRANK[0] + PIN_R * t.sin(),
        CRANK[1] - PIN_R * t.cos(),
        ROD_Z,
    ]
}

/// The lug pin with the board open by `alpha` degrees past its rest (rear
/// end up).
fn lug_pin(alpha: f32) -> [f32; 3] {
    let (s, c) = (alpha + REST).to_radians().sin_cos();
    [
        8.0,
        HINGE[0] + LUG[0] * c + LUG[1] * s,
        HINGE[1] - LUG[0] * s + LUG[1] * c,
    ]
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The rod's length pin to pin: closed board, crank pin at the bottom.
fn rod_len() -> f32 {
    dist(lug_pin(0.0), crank_pin(0.0))
}

/// How far the board is open (degrees) at crank angle `phi`: the angle at
/// which the rod reaches from the crank pin to the lug (pivots.json).
pub fn board_angle(phi: f32) -> f32 {
    let pin = crank_pin(phi);
    let len = rod_len();
    // The lug draws away from the pin as the board opens: bisect.
    let (mut lo, mut hi) = (-10.0f32, 40.0f32);
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        if dist(lug_pin(mid), pin) < len {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Turn a north-facing drawing to `f`, as the blockstate turns the model
/// (y 90 / 180 / 270 for east / south / west, x 270 up, x 90 down).
fn face_to(draw: &mut dyn BlockEntityDrawContext, f: Dir) {
    match f {
        Dir::North => {}
        Dir::East => draw.rotate_about([0.0, 1.0, 0.0], -90.0, CENTER),
        Dir::South => draw.rotate_about([0.0, 1.0, 0.0], 180.0, CENTER),
        Dir::West => draw.rotate_about([0.0, 1.0, 0.0], 90.0, CENTER),
        Dir::Up => draw.rotate_about([1.0, 0.0, 0.0], 90.0, CENTER),
        Dir::Down => draw.rotate_about([1.0, 0.0, 0.0], -90.0, CENTER),
    }
}

fn px(v: [f32; 3]) -> [f32; 3] {
    [v[0] / 16.0, v[1] / 16.0, v[2] / 16.0]
}

/// Draw the moving parts of the bellows at `pos` facing `facing`, its
/// shaft at `rpm` (0 when jammed). Every frame: the caller doesn't keep.
pub fn submit(draw: &mut dyn BlockEntityDrawContext, pos: Pos, facing: Dir, rpm: f64) {
    let Some(refs) = *REFS.lock().unwrap_or_else(|e| e.into_inner()) else {
        return;
    };
    let now = draw.animation_time();
    let theta = (now * rpm * 0.3 + track(pos, 1, rpm, now)) % 360.0;
    // The shaft turns about the world's +axis; the model's socket is its +z,
    // which is the world's -axis when the socket faces a negative direction.
    let socket = facing.opposite();
    let phi = if socket.is_positive() { theta } else { -theta } as f32;
    let alpha = board_angle(phi);
    let pin = crank_pin(phi);
    let lug = lug_pin(alpha);
    let opts = TerrainModelOptions::default;
    let [board, crank, rod, bag @ ..] = refs;
    let hinge = px([8.0, HINGE[0], HINGE[1]]);
    draw.push();
    face_to(draw, facing);
    // The crank, with the shaft.
    draw.push();
    draw.rotate_about([0.0, 0.0, 1.0], phi, px(CRANK));
    let _ = draw.terrain_model(crank, opts());
    draw.pop();
    // The board, rear end up (a negative turn about +x), from its rest.
    draw.push();
    draw.rotate_about([1.0, 0.0, 0.0], -(alpha + REST), hinge);
    let _ = draw.terrain_model(board, opts());
    draw.pop();
    // The pleats fan with it: pleat k (1 bottom) by k/5 of the board's angle.
    for (k, pleat) in bag.into_iter().enumerate() {
        draw.push();
        draw.rotate_about(
            [1.0, 0.0, 0.0],
            -(alpha + REST) * (k + 1) as f32 / 5.0,
            hinge,
        );
        let _ = draw.terrain_model(pleat, opts());
        draw.pop();
    }
    // The rod: its lower eye on the crank pin, aimed at the lug.
    let d = [lug[0] - pin[0], lug[1] - pin[1], lug[2] - pin[2]];
    let l = dist(lug, pin).max(1e-3);
    let d = [d[0] / l, d[1] / l, d[2] / l];
    let tilt_x = d[2].clamp(-1.0, 1.0).asin().to_degrees();
    let tilt_z = (-d[0]).atan2(d[1]).to_degrees();
    draw.push();
    draw.translate(px(pin));
    draw.rotate_about([0.0, 0.0, 1.0], tilt_z, [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], tilt_x, [0.0; 3]);
    draw.translate(px(ROD_EYE).map(|v| -v));
    let _ = draw.terrain_model(rod, opts());
    draw.pop();
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The linkage matches pivots.json's table.
    #[test]
    fn board_follows_the_table() {
        for (phi, open) in [
            (0.0, 0.0),
            (90.0, 8.91),
            (150.0, 18.15),
            (180.0, 19.61),
            (270.0, 8.91),
        ] {
            let a = board_angle(phi);
            assert!((a - open).abs() < 0.1, "{phi}: {a} vs {open}");
        }
    }
}
