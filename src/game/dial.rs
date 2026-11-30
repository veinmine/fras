//! The upright dial of the pressure gauge and the tachometer (art/styles/gauges.md).
//!
//! The block model is the case, its face looking north in model space, and
//! its stem; the blockstate turns it about Y by the dial's direction. That
//! direction is the gauge's `facing` when it is horizontal (the face looks
//! away from the block it reads), and `turn` when the gauge sits on top of or
//! under that block (`turn` is set at placement to face the player). The code
//! turns the same way and draws the needle (`part/gauge_needle_v<n>`) about the
//! dial's centre, and for the tachometer a friction roller on the shaft.

use mod_api::BlockEntityDrawContext;

use super::draw::CENTER;
use super::part_models;
use crate::sim::geom::{Axis, Dir, Pos};

/// The dial variants (gauges.md); the default for blocks saved before them.
pub const VARIANTS: u8 = 4;
pub const DEFAULT_VARIANT: u8 = 2;

/// The scale each variant sweeps, degrees (V4 is a half dial).
pub fn sweep(variant: u8) -> f32 {
    if variant == 4 { 180.0 } else { 270.0 }
}

/// The needle's turn about the dial's normal (degrees, counterclockwise
/// seen from behind) for a reading `frac` of the scale: 0 at the left end
/// as you face the dial, 1 at the right end, over the top.
pub fn needle_angle(variant: u8, frac: f32) -> f32 {
    let s = sweep(variant);
    -s / 2.0 + s * frac.clamp(0.0, 1.0)
}

/// The direction the dial looks.
pub fn looks(facing: Dir, turn: Dir) -> Dir {
    if facing.axis() == Axis::Y {
        turn
    } else {
        facing
    }
}

/// The Y turn (degrees, as `rotate_about`) taking the north-facing dial frame
/// to a dial that looks `d`, as the blockstate's y rotation turns the model.
fn y_turn(d: Dir) -> f32 {
    match d {
        Dir::East => -90.0,
        Dir::South => 180.0,
        Dir::West => 90.0,
        _ => 0.0,
    }
}

/// Draw the needle of a dial reading `frac` of its scale.
pub fn needle(
    draw: &mut dyn BlockEntityDrawContext,
    variant: u8,
    facing: Dir,
    turn: Dir,
    frac: f32,
) {
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], y_turn(looks(facing, turn)), CENTER);
    draw.rotate_about([0.0, 0.0, 1.0], needle_angle(variant, frac), CENTER);
    let name = format!("gauge_needle_v{}", variant.clamp(1, VARIANTS));
    part_models::draw_plain(draw, &name);
    draw.pop();
}

/// The tachometer's friction roller, pressed on the shaft it reads (the
/// block behind `facing`) and turning with it. `shaft` is that shaft's axis.
#[allow(dead_code)]
pub fn roller(draw: &mut dyn BlockEntityDrawContext, pos: Pos, facing: Dir, shaft: Axis, rpm: f64) {
    if shaft == facing.axis() {
        return;
    }
    // The shaft's centre is one block behind; the roller (1.5 texels round)
    // rides on a 2-texel shaft, 3.5 texels out toward the dial.
    let s = facing.step();
    let back = (16.0 - 3.5) / 16.0;
    let off = [
        -(s[0] as f32) * back,
        -(s[1] as f32) * back,
        -(s[2] as f32) * back,
    ];
    let pivot = [0.5 + off[0], 0.5 + off[1], 0.5 + off[2]];
    draw.push();
    draw.translate(off);
    super::draw::spin(draw, pos, 30, shaft, pivot, -rpm * 2.0 / 1.5, 0.0);
    part_models::draw(draw, "tach_roller", None, shaft, true);
    draw.still();
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needle_sweeps_from_left_over_the_top_to_right() {
        assert_eq!(needle_angle(2, 0.0), -135.0);
        assert_eq!(needle_angle(2, 0.5), 0.0);
        assert_eq!(needle_angle(2, 1.0), 135.0);
        assert_eq!(needle_angle(4, 0.0), -90.0);
        assert_eq!(needle_angle(4, 2.0), 90.0);
    }

    #[test]
    fn a_dial_on_top_looks_its_turn_and_on_a_side_away_from_the_block() {
        assert_eq!(looks(Dir::Up, Dir::East), Dir::East);
        assert_eq!(looks(Dir::Down, Dir::West), Dir::West);
        assert_eq!(looks(Dir::South, Dir::East), Dir::South);
    }
}
