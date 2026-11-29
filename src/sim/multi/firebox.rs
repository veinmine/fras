//! The firebox multiblock (boilers spec 3): a box of firebox blocks that
//! burns as one fire, heats exactly one boiler and is at most half its size.

use std::collections::BTreeSet;

use super::boiler::firebox_spots;
use super::shape::{self, Cuboid, Group, Refusal};
use crate::sim::geom::{Dir, Pos};

/// The most blocks one firebox holds in tier 1 *(tune)*.
pub const LIMIT: usize = 12;
/// A firebox may be at most this share of its boiler's blocks *(tune)*.
pub const MAX_SHARE: f64 = 0.5;

/// A box: no side longer than twice the shortest (spec 3.1) *(tune)*.
pub fn is_box(c: &Cuboid) -> bool {
    let [a, _, c] = c.sides();
    c <= 2 * a
}

/// Whether a group of firebox blocks forms one firebox: a full cuboid of at
/// most `LIMIT` blocks that is a box.
pub fn check(group: &Group) -> Result<Cuboid, Refusal> {
    let c = shape::check(group, LIMIT)?;
    if is_box(&c) {
        Ok(c)
    } else {
        Err(Refusal::NotBox)
    }
}

/// The most firebox blocks a boiler of `n` blocks takes: half, but at least
/// one, so a 1-block boiler takes a 1-block firebox.
pub fn max_blocks(n: usize) -> usize {
    ((n as f64 * MAX_SHARE).floor() as usize).max(n.min(1))
}

/// Why a formed firebox heats nothing (spec 3.2).
#[derive(Clone, Debug, PartialEq)]
pub enum Idle {
    /// It touches no boiler.
    NoBoiler,
    /// It touches two (or more) boilers: a firebox heats one.
    TwoBoilers,
    /// It is more than half its boiler: its blocks, and what the boiler takes.
    TooBig { blocks: usize, takes: usize },
    /// Another firebox heats its boiler: that one's lowest corner.
    Taken(Pos),
}

/// The order fireboxes win a boiler in: the lowest, then by X, then by Z.
fn rank(c: &Cuboid) -> (i32, i32, i32) {
    (c.min.y, c.min.x, c.min.z)
}

/// Which boiler each firebox heats (an index into `boilers`), or why it
/// heats none. One to one: a firebox touching two boilers, too big for its
/// boiler, or second on a boiler heats nothing. The result does not depend
/// on the order of either list beyond the indices it returns.
pub fn pair(fires: &[Cuboid], boilers: &[Cuboid]) -> Vec<Result<usize, Idle>> {
    let spots: Vec<BTreeSet<Pos>> = boilers.iter().map(firebox_spots).collect();
    let mut out: Vec<Result<usize, Idle>> = fires
        .iter()
        .map(|f| {
            let blocks = f.positions();
            let touching: Vec<usize> = (0..boilers.len())
                .filter(|&b| blocks.iter().any(|p| spots[b].contains(p)))
                .collect();
            match touching[..] {
                [] => Err(Idle::NoBoiler),
                [b] => {
                    let takes = max_blocks(boilers[b].volume());
                    if f.volume() > takes {
                        Err(Idle::TooBig {
                            blocks: f.volume(),
                            takes,
                        })
                    } else {
                        Ok(b)
                    }
                }
                _ => Err(Idle::TwoBoilers),
            }
        })
        .collect();
    // On each boiler the first by position wins; the rest stand idle.
    for b in 0..boilers.len() {
        let mut on: Vec<usize> = (0..fires.len()).filter(|&i| out[i] == Ok(b)).collect();
        on.sort_by_key(|&i| (rank(&fires[i]), fires[i].min));
        if let Some((&first, rest)) = on.split_first() {
            for &i in rest {
                out[i] = Err(Idle::Taken(fires[first].min));
            }
        }
    }
    out
}

/// The door face: the holder's facing, unless it faces into the boiler or
/// is vertical, then the face away from the boiler (spec 3.4).
pub fn door(fire: &Cuboid, facing: Dir, boiler: Option<&Cuboid>) -> Dir {
    let into = |d: Dir| {
        boiler.is_some_and(|b| {
            fire.positions()
                .into_iter()
                .any(|p| b.contains(p.offset(d)))
        })
    };
    if facing.axis() != crate::sim::geom::Axis::Y && !into(facing) {
        return facing;
    }
    Dir::HORIZONTAL
        .into_iter()
        .find(|d| into(d.opposite()))
        .or_else(|| Dir::HORIZONTAL.into_iter().find(|d| !into(*d)))
        .unwrap_or(Dir::North)
}

/// The blocks that draw the door and glow: the bottom row of the door face,
/// centred (the middle one of an odd row of three).
pub fn door_blocks(fire: &Cuboid, door: Dir) -> Vec<Pos> {
    let face: Vec<Pos> = fire
        .bottom()
        .into_iter()
        .filter(|p| !fire.contains(p.offset(door)))
        .collect();
    if face.len() == 3 { vec![face[1]] } else { face }
}

/// The block holding a firebox's fuel and timer: its lowest corner.
pub fn holder(fire: &Cuboid) -> Pos {
    fire.min
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cub(min: Pos, size: [i32; 3]) -> Cuboid {
        Cuboid { min, size }
    }

    fn form(c: Cuboid) -> Result<Cuboid, Refusal> {
        let set: BTreeSet<Pos> = c.positions().into_iter().collect();
        let g = shape::group(c.min, &|p| set.contains(&p), LIMIT);
        check(&g)
    }

    #[test]
    fn every_box_shape_forms_and_long_ones_dont() {
        let o = Pos::new(4, 60, -2);
        for [a, b, c] in [
            [1, 1, 1],
            [1, 1, 2],
            [1, 2, 2],
            [2, 2, 1],
            [2, 2, 2],
            [2, 2, 3],
        ] {
            for s in [
                [a, b, c],
                [a, c, b],
                [b, a, c],
                [b, c, a],
                [c, a, b],
                [c, b, a],
            ] {
                assert_eq!(form(cub(o, s)), Ok(cub(o, s)), "{s:?}");
            }
        }
        for s in [[1, 1, 3], [3, 1, 1], [1, 4, 1], [1, 1, 4]] {
            assert_eq!(form(cub(o, s)), Err(Refusal::NotBox), "{s:?}");
        }
        // Boxes, but over the limit of 12.
        assert!(is_box(&cub(o, [2, 3, 3])) && is_box(&cub(o, [3, 3, 3])));
        assert!(matches!(form(cub(o, [2, 3, 3])), Err(Refusal::TooBig(_))));
        assert!(matches!(form(cub(o, [3, 3, 3])), Err(Refusal::TooBig(_))));
        assert!(matches!(form(cub(o, [2, 2, 5])), Err(Refusal::TooBig(_))));
    }

    #[test]
    fn a_firebox_is_at_most_half_its_boiler() {
        let boiler = cub(Pos::new(0, 1, 0), [1, 1, 4]);
        let two = cub(Pos::new(0, 0, 0), [1, 1, 2]);
        assert_eq!(pair(&[two], &[boiler]), vec![Ok(0)]);
        let three = cub(Pos::new(0, 0, 0), [1, 1, 3]);
        assert_eq!(
            pair(&[three], &[boiler]),
            vec![Err(Idle::TooBig {
                blocks: 3,
                takes: 2
            })]
        );
        assert_eq!(max_blocks(16), 8);
        assert_eq!(max_blocks(4), 2);
        assert_eq!(max_blocks(1), 1);
        assert_eq!(max_blocks(3), 1);
        assert_eq!(max_blocks(0), 0);
        // A 1-block firebox heats a 1-block boiler; a 2-block one doesn't.
        let tiny = cub(Pos::new(0, 1, 0), [1, 1, 1]);
        let one = cub(Pos::new(0, 0, 0), [1, 1, 1]);
        assert_eq!(pair(&[one], &[tiny]), vec![Ok(0)]);
        let pair2 = cub(Pos::new(0, 0, 0), [1, 1, 2]);
        assert_eq!(
            pair(&[pair2], &[tiny]),
            vec![Err(Idle::TooBig {
                blocks: 2,
                takes: 1
            })]
        );
    }

    #[test]
    fn one_to_one_pairing_does_not_depend_on_order() {
        // A 2×1×4 boiler with two fireboxes under it, and one beside it that
        // also touches a second boiler.
        let a = cub(Pos::new(0, 1, 0), [2, 1, 4]);
        let b = cub(Pos::new(3, 1, 0), [1, 1, 2]);
        let under_far = cub(Pos::new(0, 0, 2), [2, 1, 2]);
        let under_near = cub(Pos::new(0, 0, 0), [1, 1, 1]);
        let between = cub(Pos::new(2, 1, 0), [1, 1, 1]);
        let fires = [under_far, between, under_near];
        let got = pair(&fires, &[a, b]);
        assert_eq!(got[1], Err(Idle::TwoBoilers));
        // Both under it are at y 0; the lower X wins, then the lower Z.
        assert_eq!(got[0], Err(Idle::Taken(Pos::new(0, 0, 0))));
        assert_eq!(got[2], Ok(0));
        // Reversed lists give the same pairing.
        let rev = pair(&[under_near, between, under_far], &[b, a]);
        assert_eq!(rev[0], Ok(1));
        assert_eq!(rev[1], Err(Idle::TwoBoilers));
        assert_eq!(rev[2], Err(Idle::Taken(Pos::new(0, 0, 0))));
        // Alone, nothing touches.
        assert_eq!(
            pair(&[cub(Pos::new(9, 9, 9), [1, 1, 1])], &[a]),
            vec![Err(Idle::NoBoiler)]
        );
        // An idle one never takes the boiler from a working one: the big
        // one is lower but too big, so the small one beside heats.
        let small_boiler = cub(Pos::new(0, 1, 0), [1, 1, 2]);
        let big = cub(Pos::new(0, 0, 0), [1, 1, 2]);
        let side = cub(Pos::new(1, 1, 0), [1, 1, 1]);
        let got = pair(&[big, side], &[small_boiler]);
        assert!(matches!(got[0], Err(Idle::TooBig { .. })));
        assert_eq!(got[1], Ok(0));
    }

    #[test]
    fn the_door_faces_away_from_the_boiler_and_is_centred() {
        let boiler = cub(Pos::new(1, 0, 0), [1, 1, 4]);
        let fire = cub(Pos::new(0, 0, 0), [1, 1, 2]);
        // Facing east is into the boiler: the door goes west.
        assert_eq!(door(&fire, Dir::East, Some(&boiler)), Dir::West);
        assert_eq!(door(&fire, Dir::North, Some(&boiler)), Dir::North);
        let under = cub(Pos::new(0, -1, 0), [2, 1, 2]);
        assert_eq!(door(&under, Dir::South, None), Dir::South);
        // Bottom row of the door face.
        let big = cub(Pos::new(0, 0, 0), [3, 2, 2]);
        assert_eq!(door_blocks(&big, Dir::North), vec![Pos::new(1, 0, 0)]);
        assert_eq!(door_blocks(&under, Dir::North).len(), 2);
        assert_eq!(
            door_blocks(&cub(Pos::new(0, 0, 0), [1, 1, 1]), Dir::East).len(),
            1
        );
    }
}
