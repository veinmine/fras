//! The furnace damper's moving parts (regulation spec 4.5): the flap, its
//! crank arm and the plate's pointer turn about the hinge pin by the opening,
//! and the push rod runs from the arm's end up to the diaphragm capsule. The
//! frame, grille, capsule and plate are the block model. The opening comes
//! from the server (`opening`, synced when it moves by more than 0.02); the
//! drawing eases toward it every frame, so the flap swings rather than steps.
//!
//! Model space as the block model (art/styles brass_more.py): y out of the
//! firebox's face, +z up on a side face; the blockstate turns it like an end
//! rod (`END_ROD` in tools/gen_content.py), and so does `face_to`.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::BlockEntityDrawContext;

use super::draw::{CENTER, boxed, faces, stage};
use super::part_models;
use crate::sim::geom::{Axis, Dir, Pos};

/// The flap's swing from shut to wide open, degrees.
pub const MAX_ANGLE: f32 = 90.0;
/// The hinge pin's line (y, z), texels; the parts turn about x through it.
const PIN: [f32; 2] = [2.2, 10.0];
/// The crank arm, pin to rod eye, texels; the capsule's underside (z).
const ARM: f32 = 2.5;
const CAPSULE: f32 = 13.0;
/// How fast the drawn flap follows the synced opening, of its whole swing per
/// second: a little faster than the flap moves (0.25 per second, spec 4.2),
/// so it keeps up without jumping between syncs.
const FOLLOW: f32 = 0.4;

/// The opening last drawn at each damper, and when (animation ticks).
static SHOWN: Mutex<Option<HashMap<Pos, (f32, f64)>>> = Mutex::new(None);

/// The opening to draw at `pos` now: the last one drawn, moved toward `h` at
/// `FOLLOW` per second. A damper seen for the first time shows `h` at once.
pub fn eased(pos: Pos, h: f32, now: f64) -> f32 {
    let mut guard = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    let (shown, then) = map.get(&pos).copied().unwrap_or((h, now));
    let next = follow(shown, h, ((now - then) / 20.0) as f32);
    map.insert(pos, (next, now));
    next
}

/// One frame of following: from `shown` toward `h` over `dt` seconds.
fn follow(shown: f32, h: f32, dt: f32) -> f32 {
    let step = FOLLOW * dt.clamp(0.0, 1.0);
    if (h - shown).abs() <= step {
        h
    } else {
        shown + step * (h - shown).signum()
    }
}

/// Turn the up-facing model to `f`, as the blockstate does (`END_ROD`: x 90
/// for the sides, then y by the side; x 180 for down).
fn face_to(draw: &mut dyn BlockEntityDrawContext, f: Dir) {
    let y = |draw: &mut dyn BlockEntityDrawContext, deg: f32| {
        draw.rotate_about([0.0, 1.0, 0.0], deg, CENTER)
    };
    match f {
        Dir::Up => {}
        Dir::Down => draw.rotate_about([1.0, 0.0, 0.0], -180.0, CENTER),
        side => {
            match side {
                Dir::South => y(draw, -180.0),
                Dir::East => y(draw, -90.0),
                Dir::West => y(draw, -270.0),
                _ => {}
            }
            draw.rotate_about([1.0, 0.0, 0.0], -90.0, CENTER);
        }
    }
}

/// Draw the damper at `pos` facing `facing`, its synced opening `h`.
pub fn submit(draw: &mut dyn BlockEntityDrawContext, pos: Pos, facing: Dir, h: f64) {
    let open = eased(pos, h.clamp(0.0, 1.0) as f32, draw.animation_time());
    let angle = MAX_ANGLE * open;
    let pin = [0.5, PIN[0] / 16.0, PIN[1] / 16.0];
    draw.push();
    face_to(draw, facing);
    draw.push();
    draw.rotate_about([1.0, 0.0, 0.0], angle, pin);
    part_models::draw_staged(draw, "damper_flap", stage());
    part_models::draw_staged(draw, "damper_arm", stage());
    part_models::draw_staged(draw, "damper_pointer", None);
    draw.pop();
    // The push rod, from the arm's end up to the capsule.
    let (s, c) = angle.to_radians().sin_cos();
    let (y, z) = (PIN[0] + ARM * c, PIN[1] + ARM * s);
    let steel = super::skin::get("steel");
    boxed(
        draw,
        ([7.6, y - 0.3, z], [8.4, y + 0.3, CAPSULE]),
        faces(Axis::Z, steel, steel),
    );
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flap_follows_its_opening_without_jumping() {
        // A sync from shut to half open: a tenth of a second moves it 0.04.
        assert!((follow(0.0, 0.5, 0.1) - 0.04).abs() < 1e-6);
        // It arrives and stays.
        assert_eq!(follow(0.49, 0.5, 0.1), 0.5);
        assert_eq!(follow(0.5, 0.5, 0.1), 0.5);
        // And closes the same way.
        assert!((follow(1.0, 0.0, 0.5) - 0.8).abs() < 1e-6);
        // A long pause (a frame after a second or more) moves at most 0.4.
        assert!((follow(0.0, 1.0, 5.0) - 0.4).abs() < 1e-6);
    }

    #[test]
    fn the_rod_ends_under_the_capsule_at_every_opening() {
        for k in 0..=10 {
            let a = (MAX_ANGLE * k as f32 / 10.0).to_radians();
            let z = PIN[1] + ARM * a.sin();
            assert!(z <= CAPSULE, "{k}: {z}");
        }
    }
}
