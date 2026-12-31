//! Starling: Orbital Laser's bulk block edits and column reads on the shared game.
//! The window queues them (`starling/orbital_support.rs` in the client crate) and the
//! server thread applies them in the owner's level; they live here as an extension of
//! every side game (`OrbitalEditExt`, like `SharedGameExt1`) so both reach them: the
//! client for its own world, the server through `ServerGame`. The turn names the world
//! (`lp.common.lv.world`); the game the registries and hooks.
//! A removed jukebox's song only the server can stop, so the apply reports those
//! positions (`removed_jukeboxes`) and the server caller stops them.
use mod_api::Heightmap;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};
use sunrise_command::{Reader, args::BlockInput, block};
use sunrise_level::fast_hash::{FxHashMap, FxHashSet};
use sunrise_world::registry::{BlockRegistry, BlockStateId};

use crate::game::native_hooks::SharedGameExt1 as _;

#[derive(Clone, Debug)]
pub struct OrbitalBlockRun {
    pub x: i32,
    pub z: i32,
    pub y: i32,
    pub height: u32,
    pub block: u16,
    pub surface: Option<Heightmap>,
    pub only: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct OrbitalBlockEdit {
    pub palette: Vec<String>,
    pub filters: Vec<String>,
    pub runs: Vec<OrbitalBlockRun>,
}

/// One column read's answer: the palette of state names `blocks` indexes, the surface
/// base of each column and the blocks and biome tints read per column.
#[derive(Clone, Debug)]
pub struct OrbitalColumnBlocks {
    pub tag: u32,
    pub palette: Vec<String>,
    pub bases: Vec<Option<i32>>,
    pub blocks: Vec<u16>,
    pub tints: Vec<u32>,
}

fn heightmap_code(h: Heightmap) -> u8 {
    if h == Heightmap::WorldSurface {
        0
    } else if h == Heightmap::MotionBlocking {
        1
    } else {
        2
    }
}

/// BlockPredicateArgument test, against the registry and the block tags:
/// a `#tag` is looked up by its path in `tags[0]`, then by its whole id in
/// `tags[1]` (as `Game::block_matches` reads them). (Ported from pocket's commands.)
fn block_input_matches(
    registry: &BlockRegistry,
    tags: [&HashMap<String, HashSet<String>>; 2],
    b: &BlockInput,
    state: BlockStateId,
) -> bool {
    let Some(s) = registry.state(state) else {
        return false;
    };
    let name_ok = if b.tag {
        let tag = b.id.trim_start_matches("minecraft:");
        tags[0]
            .get(tag)
            .or_else(|| tags[1].get(&b.id))
            .is_some_and(|set| {
                set.contains(&s.name) || set.contains(s.name.trim_start_matches("minecraft:"))
            })
    } else {
        s.name == b.id
    };
    name_ok
        && b.properties
            .iter()
            .all(|(k, v)| s.properties.get(k) == Some(v))
}

impl crate::game::CommonGame<'_> {
    /// The state `b` names in this game's registry (`argument.block.id.invalid` when
    /// the id or a property value is unknown), as a block argument resolves it.
    pub fn block_state(
        &self,
        b: &BlockInput,
    ) -> Result<BlockStateId, sunrise_command::CommandError> {
        let state = sunrise_world::chunk::BlockState {
            name: b.id.clone(),
            properties: b.properties.iter().cloned().collect(),
        };
        self.pack
            .assets
            .registry
            .resolve(&state)
            .map_err(|_| sunrise_command::CommandError::tr("argument.block.id.invalid", &[&b.id]))
    }
}

/// Orbital's bulk edits and column reads on whichever side game runs them.
pub trait OrbitalEditExt<'g>: crate::game::SideGame<'g> {
    fn orbital_apply_edit_here(
        &mut self,
        lp: &mut crate::game::Turn<Self::TurnSide>,
        edit: &OrbitalBlockEdit,
        removed_jukeboxes: &mut Vec<[i32; 3]>,
    ) -> Result<u64, String> {
        if edit.filters.len() > 65_536 {
            return Err("more than 65536 filters".into());
        }
        let parse = |name: &str, testing: bool| -> Result<BlockInput, String> {
            let mut reader = Reader::new(name);
            let b = block::parse(&mut reader, &self.ui.registries, testing)
                .map_err(|e| format!("{name:?}: {}", e.message.plain()))?;
            if reader.can_read() {
                return Err(format!("{name:?}: more after the block"));
            }
            Ok(b)
        };
        let mut palette = Vec::with_capacity(edit.palette.len());
        for name in &edit.palette {
            let b = parse(name, false)?;
            let state = self
                .block_state(&b)
                .map_err(|e| format!("{name:?}: {}", e.message.plain()))?;
            palette.push(state.0);
        }
        let filters = edit
            .filters
            .iter()
            .map(|f| parse(f, true))
            .collect::<Result<Vec<_>, _>>()?;
        let min_y = lp.common.lv.world.shape.min_y;
        let mut heights: FxHashMap<(i32, i32, u8), i32> = FxHashMap::default();
        let mut runs = Vec::with_capacity(edit.runs.len());
        for r in &edit.runs {
            if r.height == 0 {
                continue;
            }
            let Some(&state) = palette.get(r.block as usize) else {
                return Err(format!("palette index {} out of bounds", r.block));
            };
            if let Some(only) = r.only
                && only as usize >= filters.len()
            {
                return Err(format!("filter index {only} out of bounds"));
            }
            let base = match r.surface {
                None => i64::from(r.y),
                Some(h) => {
                    let key = (r.x, r.z, heightmap_code(h));
                    let top = *heights.entry(key).or_insert_with(|| {
                        self.loaded_column_heights(&lp.common.lv.world, &[(r.x, r.z)], h)[0]
                            .unwrap_or(min_y)
                    });
                    i64::from(top) + i64::from(r.y)
                }
            };
            let clamp = |v: i64| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
            runs.push(sunrise_level::block_edit::Run {
                x: r.x,
                z: r.z,
                y0: clamp(base),
                y1: clamp(base + i64::from(r.height) - 1),
                state,
                only: r.only.map(|f| f as usize),
            });
        }
        self.ensure_stateful_entity_table(lp);
        let stateful = lp.common.lv.world.block_entities.stateful_entities();
        let registry = self.pack.assets.registry;
        let facts = self.res.shared_facts();
        let watched: Vec<bool> = self.level_data.sculk_watched.to_vec();
        // Whether a state would make a block entity, worked out before the edit runs:
        // the `tracked` check below cannot borrow the turn (its `new_block_entity`
        // asks the level's hook with it) while `edit_runs` holds the world mutably.
        // Only states the cheaper checks pass on are asked, as the check itself does.
        let mut entity_exists = vec![false; registry.len()];
        for id in 0..registry.len() as u32 {
            let s = BlockStateId(id);
            if !watched.get(id as usize).copied().unwrap_or(false)
                && !facts.get(s).block_entity
                && !stateful.get(id as usize).copied().unwrap_or(false)
                && self.new_block_entity_for_state(lp, s).is_some()
            {
                entity_exists[id as usize] = true;
            }
        }
        // Starling TODO(sunrise-sync): the world's own tables
        // (`Side::world_tables`) are not reachable from here yet; the pack
        // tables stand in.
        let world_items = self.res.items();
        let tags = [&self.res.items().block_tags, &world_items.block_tags];
        let out = lp.common.lv.world.edit_runs(
            &runs,
            |f, s| {
                block_input_matches(registry, tags, &filters[f], BlockStateId(s))
            },
            |s| {
                watched.get(s as usize).copied().unwrap_or(false)
                    || facts.get(BlockStateId(s)).block_entity
                    || stateful.get(s as usize).copied().unwrap_or(false)
                    || entity_exists.get(s as usize).copied().unwrap_or(false)
            },
        );
        let mut none_entities: FxHashSet<u32> = FxHashSet::default();
        for &((x, y, z), old, new) in &out.tracked {
            let watched_now = {
                let watches = |id: u32| {
                    self.level_data
                        .sculk_watched
                        .get(id as usize)
                        .copied()
                        .unwrap_or(false)
                };
                watches(old) || watches(new)
            };
            if watched_now {
                lp.common.lv.world.watched_writes.push(
                    sunrise_level::world::WatchedWrite::from_retiring(
                        (x, y, z),
                        old,
                        new,
                        true,
                        None,
                        None,
                    ),
                );
            }
            lp.common.lv.world.block_entities.state_changed((x, y, z), old, new);
            let (was, now) = (
                self.res.facts().get(BlockStateId(old)).name.clone(),
                self.res.facts().get(BlockStateId(new)).name.clone(),
            );
            let fits = was == now
                && lp
                    .common
                    .lv
                    .world
                    .block_entities
                    .get(&(x, y, z))
                    .is_some_and(|e| e.fits(&now));
            if !fits {
                if was != now {
                    removed_jukeboxes.push([x, y, z]);
                }
                lp.common.lv.world.block_entities.remove(&(x, y, z));
                if !none_entities.contains(&new) {
                    match self.new_block_entity_for_state(lp, BlockStateId(new)) {
                        Some(entity) => {
                            lp.common
                                .lv
                                .world
                                .block_entities
                                .insert((x, y, z), entity);
                        }
                        None => {
                            none_entities.insert(new);
                        }
                    }
                }
            }
        }
        Ok(out.changed)
    }

    /// Read the blocks and biome tints of `columns` around their surface on `heightmap`:
    /// `below` blocks under the surface base and `above` over it, states named as the
    /// palette's full property strings when one of `states` matches whole.
    fn orbital_read_columns_here(
        &self,
        lp: &crate::game::Turn<Self::TurnSide>,
        columns: &[(i32, i32)],
        heightmap: Heightmap,
        (below, above): (u32, u32),
        states: &[String],
    ) -> OrbitalColumnBlocks {
        let started = Instant::now();
        let whole: Vec<BlockInput> = states
            .iter()
            .filter_map(|name| {
                let mut reader = Reader::new(name);
                match block::parse(&mut reader, &self.ui.registries, true) {
                    Ok(b) if !reader.can_read() => Some(b),
                    _ => None,
                }
            })
            .collect();
        let registry = self.pack.assets.registry;
        // Starling TODO(sunrise-sync): the world's own tables
        // (`Side::world_tables`) are not reachable from here yet; the pack
        // tables stand in.
        let world_items = self.res.items();
        let tags = [&self.res.items().block_tags, &world_items.block_tags];
        let world = &lp.common.lv.world;
        let bases = self.loaded_column_heights(world, columns, heightmap);
        let per = below.saturating_add(above) as usize;
        if per == 0 || columns.len().saturating_mul(per) > (1 << 20) {
            return OrbitalColumnBlocks {
                tag: 0,
                palette: Vec::new(),
                bases: vec![None; columns.len()],
                blocks: Vec::new(),
                tints: vec![0; columns.len().saturating_mul(3)],
            };
        }
        let mut blocks = Vec::with_capacity(columns.len() * per);
        let mut palette: Vec<String> = Vec::new();
        let mut seen: FxHashMap<u32, u16> = FxHashMap::default();
        let facts = self.res.facts();
        let mut index = |s: BlockStateId| -> u16 {
            *seen.entry(s.0).or_insert_with(|| {
                let name = if whole
                    .iter()
                    .any(|b| block_input_matches(registry, tags, b, s))
                {
                    self.state_string(s)
                } else {
                    facts.get(s).name.to_string()
                };
                let i = palette.iter().position(|n| *n == name).unwrap_or_else(|| {
                    palette.push(name);
                    palette.len() - 1
                });
                i as u16
            })
        };
        let min_y = world.shape.min_y;
        let top = min_y + world.shape.height - 1;
        let biomes = self.res.biomes();
        let mut tints = Vec::with_capacity(columns.len() * 3);
        for (&(x, z), base) in columns.iter().zip(&bases) {
            match base.and_then(|b| {
                world
                    .chunks
                    .get(&(x >> 4, z >> 4))
                    .map(|c| c.biome(x, b - 1, z))
            }) {
                Some(id) => {
                    let b = biomes.get(id);
                    tints.extend([
                        biomes.grass(id, f64::from(x), f64::from(z)),
                        b.foliage,
                        b.water,
                    ]);
                }
                None => tints.extend([0, 0, 0]),
            }
            match base {
                Some(b) => {
                    let y0 = b - below as i32;
                    for y in y0..y0 + per as i32 {
                        let s = if (min_y..=top).contains(&y) {
                            world.block(x, y, z)
                        } else {
                            world.air
                        };
                        blocks.push(index(s));
                    }
                }
                None => {
                    let air = index(world.air);
                    blocks.extend(std::iter::repeat_n(air, per));
                }
            }
        }
        let ms = started.elapsed().as_secs_f32() * 1000.0;
        if self.options.spikes.is_some_and(|threshold| ms > threshold) {
            log::info!(
                "Horizon: slow orbital column read {ms:.1} ms ({} columns)",
                columns.len()
            );
        }
        OrbitalColumnBlocks {
            tag: 0,
            palette,
            bases,
            blocks,
            tints,
        }
    }
}

impl<'g, G: crate::game::SideGame<'g>> OrbitalEditExt<'g> for G {}
