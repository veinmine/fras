//! Multiblocks, free of the game (multiblocks spec, spec 4): which blocks form
//! one boiler or tank, where fireboxes and domes go, where an engine's
//! cylinders go.
//!
//! - `shape`: same-kind groups (a capped flood fill), the cuboid rule, the long axis;
//! - `boiler`: firebox positions, water and temperature on split and merge;
//! - `engine`: a flywheel's plane and its cylinder positions;
//! - `firebox`: the firebox multiblock (boilers spec 3): the box rule, the
//!   size cap and which boiler each one heats.

pub mod boiler;
pub mod engine;
pub mod firebox;
pub mod shape;

/// A flat boiler's share of its material's rating (boilers spec 2.1) *(tune)*.
pub const FLAT_SHARE: f64 = 2.0 / 3.0;

/// The kinds of block that form cuboid multiblocks. Different kinds never
/// join, and may touch (spec 4, 3.1).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ShellKind {
    CopperBoiler,
    IronBoiler,
    Tank,
}

impl ShellKind {
    pub const ALL: [ShellKind; 3] = [
        ShellKind::CopperBoiler,
        ShellKind::IronBoiler,
        ShellKind::Tank,
    ];

    /// The most blocks one multiblock of this kind holds.
    pub fn limit(self) -> usize {
        match self {
            ShellKind::CopperBoiler => 4,
            ShellKind::IronBoiler => 16,
            ShellKind::Tank => 27,
        }
    }

    pub fn is_boiler(self) -> bool {
        !matches!(self, ShellKind::Tank)
    }

    /// Rated pressure of a boiler or tank of this shape, bar: a flat
    /// boiler has two thirds of its material's (boilers spec 2.1).
    pub fn rating_of(self, c: &shape::Cuboid) -> f64 {
        if self.is_boiler() && !c.is_round() {
            self.rating() * FLAT_SHARE
        } else {
            self.rating()
        }
    }

    /// Rated pressure of the material (a round boiler's), bar.
    pub fn rating(self) -> f64 {
        use crate::sim::steam::fail;
        match self {
            ShellKind::CopperBoiler => fail::COPPER_BOILER,
            ShellKind::IronBoiler => fail::IRON_BOILER,
            ShellKind::Tank => fail::STEAM_TANK,
        }
    }

    /// The shell temperature a dry boiler ruptures at.
    pub fn dry_limit(self) -> f64 {
        use crate::sim::steam::fail;
        match self {
            ShellKind::CopperBoiler => fail::COPPER_DRY,
            _ => fail::IRON_DRY,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ShellKind::CopperBoiler => "copper_boiler",
            ShellKind::IronBoiler => "iron_boiler",
            ShellKind::Tank => "storage_tank",
        }
    }

    pub fn from_name(name: &str) -> Option<ShellKind> {
        ShellKind::ALL.into_iter().find(|k| k.name() == name)
    }
}
