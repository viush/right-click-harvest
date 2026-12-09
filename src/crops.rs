//! Pure-Rust crop metadata, state parsing, and replant helpers for Right-Click Harvest.

/// Definition of a harvestable crop block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CropSpec {
    /// Block ID, e.g. `"minecraft:wheat"`.
    pub block_id: &'static str,
    /// Maximum (mature) `age` property value.
    pub max_age: u8,
    /// Item ID consumed when replanting, e.g. `"minecraft:wheat_seeds"`.
    pub seed_item: &'static str,
}

/// Vanilla crops supported by Right-Click Harvest.
pub const CROPS: &[CropSpec] = &[
    CropSpec {
        block_id: "minecraft:wheat",
        max_age: 7,
        seed_item: "minecraft:wheat_seeds",
    },
    CropSpec {
        block_id: "minecraft:carrots",
        max_age: 7,
        seed_item: "minecraft:carrot",
    },
    CropSpec {
        block_id: "minecraft:potatoes",
        max_age: 7,
        seed_item: "minecraft:potato",
    },
    CropSpec {
        block_id: "minecraft:beetroots",
        max_age: 3,
        seed_item: "minecraft:beetroot_seeds",
    },
    CropSpec {
        block_id: "minecraft:nether_wart",
        max_age: 3,
        seed_item: "minecraft:nether_wart",
    },
    CropSpec {
        block_id: "minecraft:cocoa",
        max_age: 2,
        seed_item: "minecraft:cocoa_beans",
    },
];

/// Look up a crop specification by block ID.
pub fn find_crop(block_id: &str) -> Option<CropSpec> {
    CROPS.iter().copied().find(|c| c.block_id == block_id)
}

/// Parse a serialized block state string like `"minecraft:cocoa[age=2,facing=north]"`
/// into `(block_id, age)` if it is a supported crop.
pub fn parse_crop_state(state_str: &str) -> Option<(CropSpec, u8)> {
    let (block_id, props) = match state_str.split_once('[') {
        Some((id, rest)) => (id, rest.strip_suffix(']')?),
        None => return None,
    };

    let spec = find_crop(block_id)?;
    let age = props
        .split(',')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == "age")
        .and_then(|(_, v)| v.parse::<u8>().ok())?;

    Some((spec, age))
}

/// If `state_str` represents a mature supported crop, return its [`CropSpec`]
/// and the replanted block state string with `age=0` (preserving any other properties).
pub fn harvestable_crop(state_str: &str) -> Option<(CropSpec, String)> {
    let (spec, age) = parse_crop_state(state_str)?;
    if age < spec.max_age {
        return None;
    }

    let (block_id, props) = state_str.split_once('[')?;
    let props = props.strip_suffix(']')?;
    let mut replanted_props = Vec::new();
    for kv in props.split(',') {
        if let Some((k, _)) = kv.split_once('=') {
            if k == "age" {
                replanted_props.push("age=0".to_string());
            } else {
                replanted_props.push(kv.to_string());
            }
        }
    }

    let replanted = format!("{block_id}[{}]", replanted_props.join(","));
    Some((spec, replanted))
}

/// Consume 1 unit of `seed_item` from a slice of `(item_id, count)` drops.
/// Returns `true` if a seed was consumed.
pub fn consume_one_seed<'a>(drops: &mut Vec<(&'a str, u32)>, seed_item: &str) -> bool {
    for (idx, (id, count)) in drops.iter_mut().enumerate() {
        if *id == seed_item && *count > 0 {
            *count -= 1;
            if *count == 0 {
                drops.remove(idx);
            }
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immature_crops_are_ignored() {
        assert_eq!(harvestable_crop("minecraft:wheat[age=6]"), None);
        assert_eq!(harvestable_crop("minecraft:beetroots[age=2]"), None);
        assert_eq!(harvestable_crop("minecraft:cocoa[age=1,facing=north]"), None);
        assert_eq!(harvestable_crop("minecraft:stone"), None);
    }

    #[test]
    fn mature_crops_reset_age_and_preserve_other_properties() {
        let (wheat, replanted) = harvestable_crop("minecraft:wheat[age=7]").unwrap();
        assert_eq!(wheat.seed_item, "minecraft:wheat_seeds");
        assert_eq!(replanted, "minecraft:wheat[age=0]");

        let (cocoa, replanted_cocoa) =
            harvestable_crop("minecraft:cocoa[age=2,facing=south]").unwrap();
        assert_eq!(cocoa.seed_item, "minecraft:cocoa_beans");
        assert_eq!(replanted_cocoa, "minecraft:cocoa[age=0,facing=south]");
    }

    #[test]
    fn all_supported_crops_recognize_max_age() {
        let cases = [
            ("minecraft:wheat[age=7]", "minecraft:wheat[age=0]"),
            ("minecraft:carrots[age=7]", "minecraft:carrots[age=0]"),
            ("minecraft:potatoes[age=7]", "minecraft:potatoes[age=0]"),
            ("minecraft:beetroots[age=3]", "minecraft:beetroots[age=0]"),
            ("minecraft:nether_wart[age=3]", "minecraft:nether_wart[age=0]"),
            ("minecraft:cocoa[age=2,facing=east]", "minecraft:cocoa[age=0,facing=east]"),
        ];
        for (input, expected) in cases {
            let (_, replanted) = harvestable_crop(input).expect(input);
            assert_eq!(replanted, expected);
        }
    }

    #[test]
    fn consume_one_seed_decrements_and_removes_empty_stack() {
        let mut drops = vec![("minecraft:wheat", 1), ("minecraft:wheat_seeds", 2)];
        assert!(consume_one_seed(&mut drops, "minecraft:wheat_seeds"));
        assert_eq!(drops, vec![("minecraft:wheat", 1), ("minecraft:wheat_seeds", 1)]);

        assert!(consume_one_seed(&mut drops, "minecraft:wheat_seeds"));
        assert_eq!(drops, vec![("minecraft:wheat", 1)]);

        assert!(!consume_one_seed(&mut drops, "minecraft:wheat_seeds"));
    }
}
