//! Chimneys (boilers spec 5), free of the game: from a firebox through at
//! most four flue blocks to a chimney column whose top is open to the sky.
//!
//! The game answers two questions: what chimney block is at a position (its
//! axis: vertical for a column, horizontal for a flue) and whether a
//! position is open to the sky (nothing with a collision shape above it).

use std::collections::{BTreeSet, VecDeque};

use crate::sim::geom::{Axis, Dir, Pos};
use crate::sim::multi::shape::Cuboid;

/// The most flue blocks between a firebox and its column *(tune)*.
pub const FLUE_MAX: u8 = 4;
/// The most blocks a search visits (a column to the build limit and a flue).
pub const SEARCH_CAP: usize = 4096;

/// What a firebox's chimney is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Chimney {
    /// Open to the sky: its blocks from the firebox to the top, and the top.
    Open { height: u32, top: Pos },
    /// A column was found but its top is covered: the highest block reached.
    Blocked(Pos),
    /// No chimney (none touches it, or its flue is broken).
    None,
}

impl Chimney {
    /// Smoke can get out.
    pub fn open(self) -> bool {
        matches!(self, Chimney::Open { .. })
    }
}

/// Find a firebox's chimney: it starts at any face but the door face and
/// climbs; flue blocks (horizontal) may turn but count toward `FLUE_MAX`.
pub fn find(
    fire: &Cuboid,
    door: Dir,
    piece: &dyn Fn(Pos) -> Option<Axis>,
    open: &dyn Fn(Pos) -> bool,
) -> Chimney {
    let mut queue: VecDeque<(Pos, u8, u32)> = VecDeque::new();
    let mut seen: BTreeSet<(Pos, u8)> = BTreeSet::new();
    for p in fire.positions() {
        for d in Dir::ALL {
            let q = p.offset(d);
            if d == door || fire.contains(q) {
                continue;
            }
            if let Some(axis) = piece(q) {
                let flues = u8::from(axis != Axis::Y);
                if flues <= FLUE_MAX && seen.insert((q, flues)) {
                    queue.push_back((q, flues, 1));
                }
            }
        }
    }
    let mut highest: Option<Pos> = None;
    while let Some((p, flues, height)) = queue.pop_front() {
        let Some(axis) = piece(p) else { continue };
        let column = axis == Axis::Y;
        if column {
            // Only the top of a column lets the smoke out (the game's
            // heightmap may not count chimney blocks).
            let top = piece(p.offset(Dir::Up)) != Some(Axis::Y);
            if top && open(p) {
                return Chimney::Open { height, top: p };
            }
            if highest.is_none_or(|h| (p.y, std::cmp::Reverse(p)) > (h.y, std::cmp::Reverse(h))) {
                highest = Some(p);
            }
        }
        if seen.len() > SEARCH_CAP {
            break;
        }
        // Up from anything; sideways only along a flue, or out of one.
        let mut next = vec![Dir::Up];
        if !column {
            next.extend(Dir::HORIZONTAL);
        }
        for d in next {
            let q = p.offset(d);
            if fire.contains(q) {
                continue;
            }
            let Some(qa) = piece(q) else { continue };
            let f = flues + u8::from(qa != Axis::Y);
            if f <= FLUE_MAX && seen.insert((q, f)) {
                queue.push_back((q, f, height + 1));
            }
        }
    }
    highest.map_or(Chimney::None, Chimney::Blocked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct World {
        pieces: BTreeMap<Pos, Axis>,
        solid: BTreeSet<Pos>,
    }

    impl World {
        fn new() -> World {
            World {
                pieces: BTreeMap::new(),
                solid: BTreeSet::new(),
            }
        }

        fn column(&mut self, at: Pos, n: i32) {
            for i in 0..n {
                self.pieces.insert(Pos::new(at.x, at.y + i, at.z), Axis::Y);
            }
        }

        fn flue(&mut self, at: Pos, axis: Axis) {
            self.pieces.insert(at, axis);
        }

        fn find(&self, fire: &Cuboid, door: Dir) -> Chimney {
            let piece = |p: Pos| self.pieces.get(&p).copied();
            // Open: no solid block and no piece anywhere above it.
            let open = |p: Pos| {
                !self
                    .solid
                    .iter()
                    .chain(self.pieces.keys())
                    .any(|q| q.x == p.x && q.z == p.z && q.y > p.y)
            };
            find(fire, door, &piece, &open)
        }
    }

    fn one() -> Cuboid {
        Cuboid {
            min: Pos::new(0, 0, 0),
            size: [1, 1, 1],
        }
    }

    #[test]
    fn a_column_on_top_is_open() {
        let mut w = World::new();
        w.column(Pos::new(0, 1, 0), 5);
        assert_eq!(
            w.find(&one(), Dir::North),
            Chimney::Open {
                height: 5,
                top: Pos::new(0, 5, 0)
            }
        );
        assert_eq!(World::new().find(&one(), Dir::North), Chimney::None);
    }

    #[test]
    fn through_a_flue_with_turns() {
        // East two, south two, then up: four flue blocks.
        let mut w = World::new();
        w.flue(Pos::new(1, 0, 0), Axis::X);
        w.flue(Pos::new(2, 0, 0), Axis::X);
        w.flue(Pos::new(2, 0, 1), Axis::Z);
        w.flue(Pos::new(2, 0, 2), Axis::Z);
        w.column(Pos::new(2, 1, 2), 3);
        assert!(w.find(&one(), Dir::North).open());
        // A fifth flue block is too far.
        let mut far = World::new();
        for x in 1..=5 {
            far.flue(Pos::new(x, 0, 0), Axis::X);
        }
        far.column(Pos::new(5, 1, 0), 3);
        assert_eq!(far.find(&one(), Dir::North), Chimney::None);
        // The door face doesn't take a chimney.
        assert_eq!(w.find(&one(), Dir::East), Chimney::None);
    }

    #[test]
    fn blocked_by_a_block_on_top_and_broken_flues() {
        let mut w = World::new();
        w.flue(Pos::new(1, 0, 0), Axis::X);
        w.column(Pos::new(1, 1, 0), 4);
        w.solid.insert(Pos::new(1, 9, 0));
        assert_eq!(
            w.find(&one(), Dir::North),
            Chimney::Blocked(Pos::new(1, 4, 0))
        );
        w.solid.clear();
        assert!(w.find(&one(), Dir::North).open());
        // A broken flue: the column stands alone.
        let mut broken = World::new();
        broken.flue(Pos::new(1, 0, 0), Axis::X);
        broken.column(Pos::new(3, 0, 0), 4);
        assert_eq!(broken.find(&one(), Dir::North), Chimney::None);
        // Two columns side by side don't join through their sides.
        let mut side = World::new();
        side.column(Pos::new(0, 1, 0), 2);
        side.solid.insert(Pos::new(0, 5, 0));
        side.column(Pos::new(1, 2, 0), 3);
        assert_eq!(
            side.find(&one(), Dir::North),
            Chimney::Blocked(Pos::new(0, 2, 0))
        );
    }

    /// The game's heightmap doesn't count chimney blocks: the column still
    /// reports its full height and its real top.
    #[test]
    fn open_ignoring_chimney_blocks() {
        let mut pieces = BTreeMap::new();
        for y in 1..=6 {
            pieces.insert(Pos::new(0, y, 0), Axis::Y);
        }
        let piece = |p: Pos| pieces.get(&p).copied();
        let open = |_: Pos| true;
        assert_eq!(
            find(&one(), Dir::North, &piece, &open),
            Chimney::Open {
                height: 6,
                top: Pos::new(0, 6, 0)
            }
        );
    }

    #[test]
    fn from_a_multiblock_firebox() {
        let fire = Cuboid {
            min: Pos::new(0, 0, 0),
            size: [2, 1, 2],
        };
        let mut w = World::new();
        w.column(Pos::new(1, 1, 1), 2);
        assert!(w.find(&fire, Dir::North).open());
    }
}
