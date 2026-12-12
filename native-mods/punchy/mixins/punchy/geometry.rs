// Adapted from Horizon's frame_geometry.rs `hand_geometry` (MIT), rebased on this game's hand
// renderer: Punchy's arm and item poses replace vanilla's.
use super::*;
pub(super) fn render(
    game: &mut crate::game::Game<'_>,
    alpha: f64,
) -> (Vec<Vertex>, Vec<(u32, i32)>) {
    let mut out = Vec::new();
    let mut runs = Vec::new();
    // F1 hides both; a native HUD mode may keep the hands visible. The
    // replay player's hands remain visible in first person; freecam has
    // no player-view hand.
    if !fov::studio_draws_hand(
        game.studio.flying(),
        game.ui.hands_drawn(
            game.spectator(),
            game.sleeping.is_some(),
            game.camera_type.is_first_person(),
            game.player
                .as_ref()
                .is_some_and(|p| !p.health.dead_or_dying()),
            game.screen == Screen::Dead,
        ),
    ) {
        return (out, runs);
    }
    let a = alpha as f32;
    let interpolated_pitch = game.player_model.as_ref().map_or(game.pitch, |model| {
        model.previous_head_pitch + a * (game.pitch - model.previous_head_pitch)
    });
    // FirstPersonHandsAndItemsRenderer: the swing goes to the hand that
    // swings; each hand has its inverse arm height (the swap scale is 1
    // for every item but spears).
    let swing = game.swing.animation(a);
    let attacks = Hand::BOTH.map(|h| {
        if game.swing.attack_hand() == h {
            swing
        } else {
            0.0
        }
    });
    let heights = game.heights.interpolated(a);
    // The hand sway: both hands turn by a tenth of the bobs' lag.
    let to_world = game.sway.to_world(a, &game.view);
    let eye = game.eye_position().unwrap_or_default();
    let light = game.world.light(
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    );
    let packed = (u32::from(light >> 4) * 16) | ((u32::from(light & 15) * 16) << 8);
    let shown = game.hands_shown();
    let used_hand = game.used_hand();
    let spinning = game
        .player
        .as_ref()
        .is_some_and(|p| p.auto_spin_attack_ticks > 0);
    let items = punchy::rendered_items(game);
    let off_hand_empty = items[1].is_none();
    // Combat feel Legacy: a sword is held up while use is held, as 1.8.9's block looked.
    // Only the picture changes: the clicks and what they send stay 26.3's.
    let legacy_block = game.pvp_legacy_look()
        && game.right
        && game.screen == Screen::Playing
        && items[0]
            .as_ref()
            .is_some_and(|s| s.item.ends_with("_sword"))
        && match used_hand {
            None => true,
            Some(Hand::Off) => items[1]
                .as_ref()
                .is_some_and(|s| &*s.item == "minecraft:shield"),
            Some(Hand::Main) => false,
        };
    for (i, (hand, item)) in Hand::BOTH.into_iter().zip(items).enumerate() {
        if !shown[i] {
            continue;
        }
        let scale = item.as_ref().map_or(1.0, |stack| {
            game.pack
                .item_renderer
                .models
                .swap_animation_scale(&horizon_client::item_render::stack_view(stack))
        });
        let attack = attacks[i];
        let inverse_height = horizon_client::first_person::equip_displacement(heights[i], scale);
        let snapshot = if mod_api::__private::listened(mod_api::HookId::RenderHand) {
            item.as_ref()
                .filter(|stack| stack.count > 0)
                .try_into_api()
                .ok()
        } else {
            None
        };
        let mut render = mod_api::HandRender {
            player: game.own_uuid(),
            player_entity_id: game.own_entity_id(),
            hand,
            stack: snapshot.as_ref().and_then(Option::as_ref),
            partial: a,
            interpolated_pitch,
            swing: attack,
            equip: inverse_height,
            // LightCoordsUtil.pack(block, sky), as RenderHandEvent
            // gives it, not the vertex's encoding.
            packed_light: u32::from(light & 15) << 4 | u32::from(light >> 4) << 20,
            translation: [0.0; 3],
            rotation: [0.0; 3],
            scale: 1.0,
        };
        // RenderHandEvent: the mods pose the hand, draw in it or leave vanilla's out.
        if snapshot.is_some()
            && game.render_hand_cancelled(&mut render, to_world, packed, &mut out, &mut runs)
        {
            continue;
        }
        // No mod moved the hand (always so without one): no matrices to build.
        let [x, y, z] = render.translation;
        let [pitch, yaw, roll] = render.rotation;
        let pose = [x, y, z, pitch, yaw, roll, render.scale];
        let to_world = if pose == [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0] {
            to_world
        } else {
            to_world * native_hooks::hand_pose_matrix(pose)
        };
        // The main hand on its arm, the off hand on the other one.
        let left = game.settings.main_hand_left != (hand == Hand::Off);
        // A Legacy sword held up hides the off hand's shield.
        if hand == Hand::Off && legacy_block {
            continue;
        }
        let Some(stack) = item else {
            // renderArmWithItem: only the main hand's empty arm shows,
            // on the main arm (the left one with the main hand set to
            // left), and not while the player is invisible.
            if hand == Hand::Off || game.own_invisible() {
                continue;
            }
            // renderPlayerArm
            let m = to_world * crate::game::punchy::arm_pose(left, inverse_height, attack);
            runs.push((out.len() as u32, 0));
            game.first_person_arm(left, m, packed, a, &mut out);
            continue;
        };
        let item_id = game.rendered_item_id(&stack.item);
        if let Some(id) = maps::map_id(&stack) {
            use horizon_client::first_person::{MapHold, map_arm_poses, one_handed_map_pose};
            let hold = MapHold::of(hand, off_hand_empty);
            // Scale the held map independently; its supporting arms keep their normal size.
            let map_scale = glam::Mat4::from_scale(glam::Vec3::splat(
                crate::game::punchy::held_item_scale(game),
            ));
            // renderOneHandedMap and renderTwoHandedMap: the arms under
            // the map, unless the player is invisible.
            if !game.own_invisible() {
                runs.push((out.len() as u32, 0));
                for (arm, pose) in map_arm_poses(hold, left, game.pitch, inverse_height, attack) {
                    game.first_person_arm(arm, to_world * pose, packed, a, &mut out);
                }
            }
            runs.push((out.len() as u32, item_id));
            match hold {
                MapHold::TwoHanded => game.two_handed_map_geometry(
                    to_world * map_scale,
                    attack,
                    inverse_height,
                    id,
                    packed,
                    &mut out,
                ),
                MapHold::OneHanded => game.held_map(
                    to_world * one_handed_map_pose(left, inverse_height, attack) * map_scale,
                    id,
                    packed,
                    &mut out,
                ),
            }
            continue;
        }
        let mut owner = game.player_owner(Some(&stack));
        // The other hand may hold an equal stack: only the used
        // hand's item is in use, only the main hand's selected.
        owner.using_this_item &= used_hand == Some(hand);
        if hand == Hand::Off {
            owner.is_selected = false;
            owner.is_carried = false;
        }
        // The hand renderer's copy of the main hand stack.
        owner.fishing_cast_with_this_item = game.main_hand_rod() && game.cast_rod() == Some(&stack);
        let using = owner.using_this_item && owner.use_item_remaining_ticks > 0;
        let ticks_used =
            owner.use_duration as f32 - (owner.use_item_remaining_ticks as f32 - a + 1.0);
        use horizon_client::first_person::ItemPose;
        use item_use::ItemUseState;
        let state = using.then(|| game.item_use_state(&stack));
        use horizon_core::use_animation::UseAnimation;
        let pose = match state {
            Some(ItemUseState::Spear(timing)) => ItemPose::Spear {
                timing,
                time_held: ticks_used,
                ticks_since_hit: game.kinetic_hit_ticks(a),
            },
            Some(ItemUseState::Other(UseAnimation::Bow)) => ItemPose::Bow { ticks_used },
            Some(ItemUseState::Other(UseAnimation::Crossbow)) | None
                if &*stack.item == "minecraft:crossbow"
                    || state.map(ItemUseState::animation) == Some(UseAnimation::Crossbow) =>
            {
                let charged = stack.data().is_some_and(|d| !d.charged.is_empty());
                ItemPose::Crossbow {
                    ticks_used: (using && !charged).then_some(ticks_used),
                    charge_duration: owner.crossbow_charge_duration as f32,
                    // Only the main hand turns a charged crossbow aside.
                    charged: charged && hand == Hand::Main,
                }
            }
            Some(ItemUseState::Other(UseAnimation::Trident)) => ItemPose::Trident { ticks_used },
            // ItemUseAnimation.BRUSH: applyBrushTransform.
            Some(ItemUseState::Other(UseAnimation::Brush)) => ItemPose::Brush {
                remaining: owner.use_item_remaining_ticks as f32,
                partial: a,
            },
            Some(ItemUseState::Other(animation)) => item_use::use_pose(
                animation,
                owner.use_item_remaining_ticks as f32,
                owner.use_duration as f32,
                a,
            ),
            _ if spinning => ItemPose::SpinAttack,
            // ItemInHandRenderer: a STAB swing of this hand jabs.
            _ if game
                .swing
                .current
                .is_some_and(|c| c.hand == hand && c.animation.kind == 2) =>
            {
                ItemPose::Stab
            }
            _ => ItemPose::Swing,
        };
        let mut m = to_world * crate::game::punchy::item_pose(left, inverse_height, attack, pose);
        // PvP & HUD's shield size (100% is vanilla's), toward the hand holding it.
        let shield_size = game.pvp_shield_size();
        if shield_size != 100 && &*stack.item == "minecraft:shield" {
            m *= glam::Mat4::from_scale(glam::Vec3::splat(f32::from(shield_size) / 100.0));
        }
        // Seeded by the player id plus the context ordinal.
        let (context, seed) = if left {
            (
                if crate::game::punchy::authored(left) {
                    horizon_assets::item_model::DisplayContext::ThirdPersonLeftHand
                } else {
                    horizon_assets::item_model::DisplayContext::FirstPersonLeftHand
                },
                3,
            )
        } else {
            (
                if crate::game::punchy::authored(left) {
                    horizon_assets::item_model::DisplayContext::ThirdPersonRightHand
                } else {
                    horizon_assets::item_model::DisplayContext::FirstPersonRightHand
                },
                4,
            )
        };
        // Punchy sets neutralize-use while resolving its vanilla item model:
        // authored clips already supply the use pose (IsUsingItemProperty and
        // UseDurationProperty mixins), so do not apply a second vanilla pose.
        if crate::game::punchy::authored(left) {
            owner.using_this_item = false;
            owner.use_item_remaining_ticks = 0;
        }
        let cit_hand = if hand == Hand::Off {
            horizon_client::cit::Hand::Off
        } else {
            horizon_client::cit::Hand::Main
        };
        let state = game.resolve_item_in_hand(&stack, context, Some(&owner), seed, cit_hand);
        // Combat feel Legacy: 1.8.9's pose for a flat item drawn with vanilla's display.
        if !crate::game::punchy::authored(left)
            && game.pvp_legacy_look()
            && !state.layers.is_empty()
            && state
                .layers
                .iter()
                .all(|l| horizon_client::first_person::is_modern_flat_display(&l.matrix, left))
            && let Some(legacy) = horizon_client::first_person::legacy_item_pose(
                left,
                inverse_height,
                attack,
                pose,
                hand == Hand::Main && legacy_block,
            )
        {
            m = to_world * legacy;
        }
        // Keep the arm pose and vanilla display transform intact; scale only the held model at
        // its own origin. This also covers custom item models and both hands.
        m *= glam::Mat4::from_scale(glam::Vec3::splat(
            crate::game::punchy::held_item_scale(game),
        ));
        runs.push((out.len() as u32, item_id));
        let light = game.world.light(
            eye[0].floor() as i32,
            eye[1].floor() as i32,
            eye[2].floor() as i32,
        );
        game.submit_item_world(
            &state,
            m,
            block_entity_render::vertex_light(light),
            &mut out,
        );
    }
    // The hand has its own submit storage, which never uses improved
    // transparency (`LevelRenderer` alone calls `setUseImprovedTransparency`):
    // a held player head stays classic.
    for vertex in &mut out {
        vertex.layer &= !horizon_client::gfx::OIT_ENTITY;
    }
    (out, runs)
}
