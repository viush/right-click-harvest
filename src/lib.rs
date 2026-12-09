//! Right-Click Harvest: native Horizon mod on `horizon-mod-api`.
//! Right-clicking a mature crop harvests its loot-table drops and replants it at age 0.

mod crops;

use crops::harvestable_crop;
use mod_api::{
    BlockUpdateFlags, Hand, Hooks, HostSide, InteractionResult, LevelDimension,
    RightClickBlockEvent, runtime::Flow,
};

#[derive(Default)]
struct Mod;

fn dimension_id(dim: &LevelDimension) -> Option<&str> {
    match dim {
        LevelDimension::Overworld => Some("minecraft:overworld"),
        LevelDimension::Nether => Some("minecraft:the_nether"),
        LevelDimension::End => Some("minecraft:the_end"),
        LevelDimension::Custom(key) => Some(key.id()),
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn right_click_block(
        &self,
        side: HostSide,
        event: &mut RightClickBlockEvent<'_>,
    ) -> Flow {
        let HostSide::Server(host) = side else {
            return Flow::Continue;
        };

        if event.click.hand != Hand::Main {
            return Flow::Continue;
        }

        let Some(dim_name) = dimension_id(&event.click.dimension) else {
            return Flow::Continue;
        };

        let Some(level) = host
            .levels()
            .list_levels()
            .into_iter()
            .find(|lvl| lvl.dimension().id(host).as_deref() == Some(dim_name))
        else {
            return Flow::Continue;
        };

        let pos = event.click.pos;
        let Some(state) = level.block_state(host, pos) else {
            return Flow::Continue;
        };
        let Some(state_str) = host.block_state_string(state) else {
            return Flow::Continue;
        };

        let Some((spec, replanted_str)) = harvestable_crop(&state_str) else {
            return Flow::Continue;
        };

        let Some(replanted_state) = host.block_state_id(&replanted_str) else {
            return Flow::Continue;
        };

        let drops = match level.block_drops(host, pos, event.click.stack, None) {
            Ok(Some(items)) => items,
            _ => return Flow::Continue,
        };

        if !matches!(
            level.set_block(
                host,
                pos,
                replanted_state,
                BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS,
            ),
            Ok(true)
        ) {
            return Flow::Continue;
        }

        let mut consumed_seed = false;
        let (x, y, z) = (pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        for stack in drops {
            let mut to_spawn = Some(stack);
            if !consumed_seed
                && to_spawn
                    .as_ref()
                    .is_some_and(|s| s.item().id(host) == spec.seed_item)
            {
                consumed_seed = true;
                to_spawn = to_spawn.and_then(|s| s.shrink(1));
            }
            if let Some(remaining) = to_spawn {
                let _ = level.spawn_item(host, x, y, z, remaining, 10);
            }
        }

        *event.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    }
}
