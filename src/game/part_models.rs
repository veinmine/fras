//! The turning parts as standalone models (Blockbench,
//! art/styles/brass/models/part): shafts, the bearing's housing, the
//! clutch's collar, pulley hubs, the crank, the stubs of cased parts, the
//! flywheel, the water wheel, the handwheel, the governor's flyballs (one
//! model per step out), the grinder's gear, the gauges' needle and the
//! tachometer's housing on the shaft it reads.
//! The code still decides where each goes and spins it; a model only gives
//! its look. A part with no model (resources that lack it) falls back to
//! the boxes `draw.rs` used before.
//!
//! Model space (texels): the axle along +Y through x = z = 8. A part that
//! sits on one face (a stub, the crank) is drawn on the +Y face, with its
//! arm, if any, along +X. `orient` turns that to an axis and face.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{BlockEntityDrawContext, ClientHost, Identifier, ModelRef, TerrainModelOptions};

use super::draw::CENTER;
use crate::sim::geom::Axis;

/// The parts, and whether each has rust stages (its iron rusts with the block).
pub const PARTS: &[(&str, bool)] = &[
    ("wooden_shaft", false),
    ("iron_shaft", true),
    ("bearing_housing", true),
    ("clutch_collar", true),
    ("clutch_collar_on", false),
    ("pulley_hub", false),
    ("crank", false),
    ("stub", false),
    ("stub_big", false),
    ("flywheel", true),
    ("water_wheel", false),
    ("handwheel", false),
    ("grinder_gear", false),
    ("gauge_needle", false),
    ("tachometer_housing_wall", false),
    ("tachometer_housing_top", false),
    ("tachometer_housing_bottom", false),
    ("damper_flap", true),
    ("damper_arm", true),
    ("damper_pointer", false),
    ("flyballs_0", true),
    ("flyballs_1", true),
    ("flyballs_2", true),
    ("flyballs_3", true),
    ("flyballs_4", true),
    ("flyballs_5", true),
    ("flyballs_6", true),
    ("flyballs_7", true),
];

const STAGES: [&str; 4] = ["spotty", "rusty", "leaking", "painted"];

/// Every standalone model id, rust stages included.
pub fn ids() -> Vec<String> {
    let mut out = Vec::new();
    for &(name, rusts) in PARTS {
        out.push(format!("fras:part/{name}"));
        if rusts {
            for s in STAGES {
                out.push(format!("fras:part/{name}_rust_{s}"));
            }
        }
    }
    out
}

static REFS: Mutex<Option<HashMap<String, ModelRef>>> = Mutex::new(None);

/// Look the models up (client setup and after each resource reload).
pub fn resolve(host: &dyn ClientHost) {
    let assets = host.render_assets();
    let mut map = HashMap::new();
    for id in ids() {
        match Identifier::parse(&id).map(|i| assets.model(&i)) {
            Ok(Ok(m)) => {
                map.insert(id, m);
            }
            other => eprintln!("[fras] part model {id}: {other:?}"),
        }
    }
    *REFS.lock().unwrap_or_else(|e| e.into_inner()) = Some(map);
}

fn get(name: &str, stage: Option<&str>) -> Option<ModelRef> {
    let guard = REFS.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.as_ref()?;
    let rusts = PARTS.iter().any(|(n, r)| *n == name && *r);
    if rusts && let Some(s) = stage {
        return map.get(&format!("fras:part/{name}_rust_{s}")).copied();
    }
    map.get(&format!("fras:part/{name}")).copied()
}

/// Turn model space (axle +Y, arm +X) to `axis`, on its positive face or
/// not: the arm then lies along the axis `draw::span` puts first across it
/// (Y for an X axle, X for Y and Z axles), as the boxes did.
pub fn orient(draw: &mut dyn BlockEntityDrawContext, axis: Axis, positive: bool) {
    let x = [1.0, 0.0, 0.0];
    let z = [0.0, 0.0, 1.0];
    match (axis, positive) {
        (Axis::Y, true) => {}
        (Axis::Y, false) => draw.rotate_about(x, 180.0, CENTER),
        (Axis::X, true) => {
            draw.rotate_about(x, 180.0, CENTER);
            draw.rotate_about(z, -90.0, CENTER);
        }
        (Axis::X, false) => draw.rotate_about(z, 90.0, CENTER),
        (Axis::Z, true) => draw.rotate_about(x, 90.0, CENTER),
        (Axis::Z, false) => draw.rotate_about(x, -90.0, CENTER),
    }
}

/// Draw part `name` (rust `stage`, if it rusts) turned to `axis` and face;
/// false when its model isn't there, for the caller to draw boxes instead.
pub fn draw(
    draw: &mut dyn BlockEntityDrawContext,
    name: &str,
    stage: Option<&str>,
    axis: Axis,
    positive: bool,
) -> bool {
    let Some(model) = get(name, stage) else {
        return false;
    };
    draw.push();
    orient(draw, axis, positive);
    let ok = draw
        .terrain_model(model, TerrainModelOptions::default())
        .is_ok();
    draw.pop();
    ok
}

/// Draw part `name` (rust `stage`, if it rusts) as it is, in the current
/// pose (false without its model).
pub fn draw_staged(draw: &mut dyn BlockEntityDrawContext, name: &str, stage: Option<&str>) -> bool {
    let Some(model) = get(name, stage) else {
        return false;
    };
    draw.terrain_model(model, TerrainModelOptions::default())
        .is_ok()
}

/// Draw part `name` as it is, in the current pose (false without its model).
pub fn draw_plain(draw: &mut dyn BlockEntityDrawContext, name: &str) -> bool {
    let Some(model) = get(name, None) else {
        return false;
    };
    draw.terrain_model(model, TerrainModelOptions::default())
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rusting_parts_have_a_model_per_stage() {
        let ids = ids();
        assert!(ids.contains(&"fras:part/iron_shaft_rust_painted".to_string()));
        assert!(!ids.contains(&"fras:part/wooden_shaft_rust_rusty".to_string()));
        let rusting = PARTS.iter().filter(|(_, r)| *r).count();
        assert_eq!(ids.len(), PARTS.len() + 4 * rusting);
    }
}
