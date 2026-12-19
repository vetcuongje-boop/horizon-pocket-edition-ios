// Run against the pinned package's src/ directory, without the game runtime.
mod config;
mod retaliation;
use retaliation::{DamageObservation, Retaliator, StageResult};

fn hit(kind: &str, owner_help: bool, damage: f32, direct: u32) -> usize {
    let mut engine = Retaliator::new(config::ServerConfig { wolf_like_cats: owner_help });
    let result = engine.stage_damage(&DamageObservation {
        victim: 1, victim_kind: kind, causing: Some(2), direct: Some(direct), health_damage: damage,
    });
    match result { StageResult::Ignored(_) => 0, StageResult::Staged(n) => n }
}
#[test]
fn self_defense_survives_owner_toggle() {
    assert_eq!(hit("minecraft:cat", false, 2., 2), 1);
}
#[test]
fn protect_owner_only_when_enabled() {
    assert_eq!(hit("minecraft:player", false, 2., 2), 0);
    assert_eq!(hit("minecraft:player", true, 2., 2), 1);
}
#[test]
fn ignore_projectiles_and_invalid_damage() {
    assert_eq!(hit("minecraft:cat", true, 2., 3), 0);
    for d in [0., -1., f32::NAN, f32::INFINITY] {
        assert_eq!(hit("minecraft:cat", true, d, 2), 0);
    }
}
#[test]
fn parse_setting() {
    assert!(config::parse(&config::example_file_contents()).config.wolf_like_cats);
    assert!(!config::parse("wolfLikeCats = false").config.wolf_like_cats);
}
#[test]
fn bounded_queue_releases_unloaded_entities() {
    let mut engine = Retaliator::new(config::ServerConfig { wolf_like_cats: false });
    for id in 10..1010 {
        let hit = DamageObservation { victim: id, victim_kind: "minecraft:cat", causing: Some(2), direct: Some(2), health_damage: 1. };
        engine.stage_damage(&hit);
    }
    assert_eq!(engine.staged_len(), retaliation::MAX_STAGED);
    assert_eq!(engine.dropped() as usize, 1000 - retaliation::MAX_STAGED);
    engine.forget(2);
    assert!(engine.is_idle());
}
#[test]
fn live_owner_toggle() {
    let mut engine = Retaliator::new(config::ServerConfig::default());
    let hit = DamageObservation { victim: 1, victim_kind: "minecraft:player", causing: Some(2), direct: Some(2), health_damage: 1. };
    engine.set_config(config::parse("wolfLikeCats = false").config);
    engine.stage_damage(&hit);
    assert_eq!(engine.staged_len(), 0);
    engine.set_config(config::parse("wolfLikeCats = true").config);
    engine.stage_damage(&hit);
    assert_eq!(engine.staged_len(), 1);
}
