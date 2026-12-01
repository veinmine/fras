//! The upright dial of the pressure gauge and the tachometer (art/styles/gauges.md).
//!
//! The block model is the case, its face looking north in model space, and
//! its stem; the blockstate turns it about Y by the dial's direction. That
//! direction is the gauge's `facing` when it is horizontal (the face looks
//! away from the block it reads), and `turn` when the gauge sits on top of or
//! under that block (`turn` is set at placement to face the player). The code
//! turns the same way and draws the needle (`part/gauge_needle`) about the
//! dial's centre. The tachometer's housing, clamped round the shaft it reads,
//! is a part drawn in the same frame, only while a plain shaft is there.

use mod_api::BlockEntityDrawContext;

use super::draw::CENTER;
use super::part_models;
use crate::sim::geom::{Axis, Dir};

/// The scale the needle sweeps, degrees, from the lower left over the top
/// to the lower right.
pub const SWEEP: f32 = 270.0;

/// The needle's turn about the dial's normal (degrees, counterclockwise
/// seen from behind) for a reading `frac` of the scale: 0 at the left end
/// as you face the dial, 1 at the right end, over the top.
pub fn needle_angle(frac: f32) -> f32 {
    -SWEEP / 2.0 + SWEEP * frac.clamp(0.0, 1.0)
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
pub fn needle(draw: &mut dyn BlockEntityDrawContext, facing: Dir, turn: Dir, frac: f32) {
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], y_turn(looks(facing, turn)), CENTER);
    draw.rotate_about([0.0, 0.0, 1.0], needle_angle(frac), CENTER);
    part_models::draw_plain(draw, "gauge_needle");
    draw.pop();
}

/// The tachometer's housing on the shaft it reads, with the end of its
/// stem: the part for its place (`wall` behind a horizontal dial, `top`
/// below a dial on top of the shaft, `bottom` above one under it), in the
/// block model's frame.
pub fn housing(draw: &mut dyn BlockEntityDrawContext, facing: Dir, turn: Dir) {
    let name = match facing {
        Dir::Up => "tachometer_housing_top",
        Dir::Down => "tachometer_housing_bottom",
        _ => "tachometer_housing_wall",
    };
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], y_turn(looks(facing, turn)), CENTER);
    part_models::draw_plain(draw, name);
    draw.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needle_sweeps_from_left_over_the_top_to_right() {
        assert_eq!(needle_angle(0.0), -135.0);
        assert_eq!(needle_angle(0.5), 0.0);
        assert_eq!(needle_angle(2.0), 135.0);
    }

    #[test]
    fn a_dial_on_top_looks_its_turn_and_on_a_side_away_from_the_block() {
        assert_eq!(looks(Dir::Up, Dir::East), Dir::East);
        assert_eq!(looks(Dir::Down, Dir::West), Dir::West);
        assert_eq!(looks(Dir::South, Dir::East), Dir::South);
    }
}
