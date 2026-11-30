//! The heat exchanger, which is also the condenser (cooling spec 5), its
//! radiators (6), and 0.6's banks of exchangers in line (waterworks spec 3, 4).

use super::Content;

/// Cooling power, kW *(tune)*.
pub const IN_AIR: f64 = 250.0;
pub const WATERLOGGED: f64 = 500.0;
pub const COPPER_RADIATOR: f64 = 125.0;
pub const IRON_RADIATOR: f64 = 75.0;
/// A waterlogged radiator gives this many times its power in air
/// (waterworks spec 4.1).
pub const WET_RADIATOR: f64 = 3.0;
pub const MAX_RADIATORS: usize = 4;
/// Heat taken out per mB, kJ: condensing exhaust, cooling hot water.
pub const CONDENSE_KJ: f64 = 26.0;
pub const COOL_KJ: f64 = 7.0;
/// A bank's throughput (an iron valve body), mB/s, and each block's share
/// of its outlet buffer, mB.
pub const THROUGHPUT: f64 = 200.0;
pub const BUFFER: f64 = 100.0;
/// The most exchangers a bank takes (waterworks spec 3.1).
pub const MAX_BANK: usize = 8;

/// What a radiator on a side face gives.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Radiator {
    /// Copper or iron, and whether it is waterlogged itself.
    Copper {
        wet: bool,
    },
    Iron {
        wet: bool,
    },
    /// An iron radiator rusted through: no cooling (rust spec 6).
    Leaking,
}

impl Radiator {
    pub fn kw(self) -> f64 {
        let wet = |w: bool| if w { WET_RADIATOR } else { 1.0 };
        match self {
            Radiator::Copper { wet: w } => COPPER_RADIATOR * wet(w),
            Radiator::Iron { wet: w } => IRON_RADIATOR * wet(w),
            Radiator::Leaking => 0.0,
        }
    }
}

/// One exchanger block's cooling power, kW: its own (more waterlogged) and
/// up to four radiators, each by its own wet state. A bank's is the sum of
/// its blocks'.
pub fn power(waterlogged: bool, radiators: &[Radiator]) -> f64 {
    let own = if waterlogged { WATERLOGGED } else { IN_AIR };
    own + radiators
        .iter()
        .take(MAX_RADIATORS)
        .map(|r| r.kw())
        .sum::<f64>()
}

/// What it turns `inlet` into, if anything.
pub fn converts(inlet: Content) -> Option<Content> {
    match inlet {
        Content::Exhaust => Some(Content::HotWater),
        Content::HotWater => Some(Content::Water),
        _ => None,
    }
}

/// How much of `inlet` a bank takes at most, mB/s, at `power` kW.
pub fn capacity(inlet: Content, power: f64) -> f64 {
    let kj = match inlet {
        Content::Exhaust => CONDENSE_KJ,
        Content::HotWater => COOL_KJ,
        _ => return 0.0,
    };
    (power / kj).min(THROUGHPUT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_from_air_water_and_radiators() {
        assert_eq!(power(false, &[]), 250.0);
        assert_eq!(power(true, &[]), 500.0);
        let (cu, fe) = (
            Radiator::Copper { wet: false },
            Radiator::Iron { wet: false },
        );
        assert_eq!(power(false, &[cu, fe]), 450.0);
        assert_eq!(power(true, &[cu; 4]), 1000.0);
        assert_eq!(power(true, &[cu; 6]), 1000.0);
        assert_eq!(power(false, &[Radiator::Leaking]), 250.0);
    }

    #[test]
    fn wet_radiators_give_three_times_dry() {
        let (cu, fe) = (Radiator::Copper { wet: true }, Radiator::Iron { wet: true });
        assert_eq!(cu.kw(), 375.0);
        assert_eq!(fe.kw(), 225.0);
        // The exchanger's own state doesn't change its radiators.
        assert_eq!(power(false, &[cu]), 625.0);
        assert_eq!(power(true, &[fe; 4]), 1400.0);
        assert_eq!(power(true, &[cu; 4]), 2000.0);
        // A leaking radiator gives nothing, wet or dry.
        assert_eq!(power(true, &[Radiator::Leaking; 4]), 500.0);
        // One fully wet block condenses one firebox block's 80 mB/s or so.
        let c = capacity(Content::Exhaust, power(true, &[cu; 4]));
        assert!((c - 76.9).abs() < 0.1, "{c}");
        // On hot water one wet block reaches the bank's cap.
        assert_eq!(capacity(Content::HotWater, 2000.0), THROUGHPUT);
    }

    #[test]
    fn capacity_on_exhaust_and_on_hot_water() {
        // One fully fitted, waterlogged exchanger condenses about one coal
        // firebox's steam (40 mB/s).
        let c = capacity(Content::Exhaust, 1000.0);
        assert!((c - 38.46).abs() < 0.01, "{c}");
        assert!((capacity(Content::Exhaust, 750.0) - 28.8).abs() < 0.1);
        assert!((capacity(Content::HotWater, 1000.0) - 142.86).abs() < 0.01);
        assert_eq!(capacity(Content::HotWater, 5000.0), THROUGHPUT);
        assert_eq!(capacity(Content::Water, 1000.0), 0.0);
        assert_eq!(converts(Content::Exhaust), Some(Content::HotWater));
        assert_eq!(converts(Content::HotWater), Some(Content::Water));
        assert_eq!(converts(Content::Steam), None);
    }
}
