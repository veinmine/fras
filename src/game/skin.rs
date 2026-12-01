//! Resource-pack skins for the parts drawn in code (shafts, bearings, the
//! flywheel, the cylinder's rods, the handwheel): each sprite they draw with
//! has a key, and a resource pack may name another block sprite for it in
//! `assets/<namespace>/fras_skin/*.json` (`{"iron": "mymod:block/dark_iron"}`).
//! Keys no pack names keep the built-in Brass and Rivets sprite. The files
//! are read on each client resource reload.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, RwLock};

use mod_api::{ClientReloadContext, ClientReloadListener, ReloadApply, ReloadResourceError};

/// The keys a skin may set, with the sprite each draws with by default.
pub const KEYS: [(&str, &str); 13] = [
    // Iron parts: iron shafts, axles, hubs, cranks, crossheads, rods.
    ("iron", "fras:block/brass/iron_dark"),
    // Bearing and housing blocks round a turning axle.
    ("housing", "fras:block/brass/trim_rivets"),
    // Wooden shafts, belt drums and the stubs of cased parts.
    ("wood_axle.side", "fras:block/brass/wood_axle"),
    ("wood_axle.end", "fras:block/brass/wood_axle_end"),
    // Polished steel: the piston rod, crank pin, spindles, valve stems.
    ("steel", "fras:block/brass/steel"),
    // The flywheel's rim and spokes.
    ("flywheel.rim", "fras:block/brass/flywheel"),
    // The manual valve's handwheel.
    ("handwheel", "fras:block/brass/brass"),
    // Brass trim: the governor's flyballs.
    ("brass", "fras:block/brass/brass"),
    // Leather belts.
    ("belt", "fras:block/brass/leather"),
    // Wooden pulleys, the crank and the water wheel.
    ("planks", "fras:block/brass/planks"),
    ("oak", "fras:block/brass/planks"),
    // Dark wood: belt drums' cheeks.
    ("dark_wood", "fras:block/brass/lagging"),
    // The trommel's screen.
    ("grille", "fras:block/brass/grille"),
];

static SKIN: LazyLock<RwLock<HashMap<String, &'static str>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Sprite names live as long as the game; each distinct one is kept once.
static NAMES: LazyLock<RwLock<HashSet<&'static str>>> =
    LazyLock::new(|| RwLock::new(HashSet::new()));

fn intern(s: &str) -> &'static str {
    if let Some(n) = NAMES.read().unwrap_or_else(|e| e.into_inner()).get(s) {
        return n;
    }
    let mut names = NAMES.write().unwrap_or_else(|e| e.into_inner());
    if let Some(n) = names.get(s) {
        return n;
    }
    let n: &'static str = Box::leak(s.to_owned().into_boxed_str());
    names.insert(n);
    n
}

/// The sprite for `key`: the skin's, or `default`.
pub fn sprite(key: &str, default: &'static str) -> &'static str {
    SKIN.read()
        .unwrap_or_else(|e| e.into_inner())
        .get(key)
        .copied()
        .unwrap_or(default)
}

/// The sprite for one of [`KEYS`].
pub fn get(key: &str) -> &'static str {
    let default = KEYS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, d)| *d)
        .unwrap_or("fras:block/brass/iron_dark");
    sprite(key, default)
}

/// A skin file's entries: known keys with string values; the rest ignored.
pub fn parse(json: &mod_api::serde_json::Value) -> Vec<(String, String)> {
    let Some(map) = json.as_object() else {
        return Vec::new();
    };
    map.iter()
        .filter(|(k, _)| KEYS.iter().any(|(key, _)| key == k))
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
        .collect()
}

/// Reads every `fras_skin/*.json`; later files (by id) win a key.
pub struct Listener;

impl ClientReloadListener for Listener {
    fn prepare(
        &self,
        context: &ClientReloadContext,
    ) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let mut next = HashMap::new();
        for id in context.list() {
            let Some(bytes) = context.read(id) else {
                continue;
            };
            match mod_api::serde_json::from_slice(bytes) {
                Ok(json) => {
                    for (k, v) in parse(&json) {
                        next.insert(k, intern(&v));
                    }
                }
                Err(e) => eprintln!("[fras] skin {id:?} skipped: {e}"),
            }
        }
        Ok(<dyn ReloadApply>::new(move || {
            *SKIN.write().unwrap_or_else(|e| e.into_inner()) = next;
        }))
    }
}

pub fn listener() -> Arc<Listener> {
    Arc::new(Listener)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::serde_json::json;

    #[test]
    fn parse_keeps_known_keys_with_string_values() {
        let got = parse(&json!({"iron": "x:block/a", "nope": "x:block/b", "steel": 3}));
        assert_eq!(got, vec![("iron".to_owned(), "x:block/a".to_owned())]);
    }

    #[test]
    fn unset_keys_keep_the_built_in_sprite() {
        assert_eq!(get("flywheel.rim"), "fras:block/brass/flywheel");
        assert_eq!(sprite("unknown", "block/stone"), "block/stone");
    }
}
