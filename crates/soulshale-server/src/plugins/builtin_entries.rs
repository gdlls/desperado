//! The static facts of entries of built-in registries that `soulshale.data` 2.5 gives as JSON
//! from `registry_entry` (game rules, mob effects, game events): what the game defines in its
//! code instead of in data packs.

use serde_json::{Value, json};
use soulshale_data::registry::GAME_EVENT;
use soulshale_game::effect::{Category, MobEffect, Operation};
use soulshale_game::level::game_event;
use soulshale_game::survival::rules::{Rule, RuleType};

/// The entry's facts as JSON, `None` for other registries or unknown entries.
pub(super) fn entry(registry: &str, entry: &str) -> Option<String> {
    let value = match registry {
        "minecraft:game_rule" => game_rule(entry)?,
        "minecraft:mob_effect" => mob_effect(entry)?,
        "minecraft:game_event" => event(entry)?,
        _ => return None,
    };
    Some(value.to_string())
}

fn game_rule(name: &str) -> Option<Value> {
    let info = Rule::by_name(name)?.info();
    Some(match info.kind {
        RuleType::Bool => json!({"type": "bool", "default": info.default != 0}),
        RuleType::Int { min, max } => {
            json!({"type": "int", "default": info.default, "min": min, "max": max})
        }
    })
}

fn mob_effect(name: &str) -> Option<Value> {
    let info = MobEffect::by_name(name)?.info();
    let category = match info.category {
        Category::Beneficial => "beneficial",
        Category::Harmful => "harmful",
        Category::Neutral => "neutral",
    };
    let modifiers: Vec<Value> = info
        .modifiers
        .iter()
        .map(|m| {
            let operation = match m.operation {
                Operation::AddValue => "add_value",
                Operation::AddMultipliedBase => "add_multiplied_base",
                Operation::AddMultipliedTotal => "add_multiplied_total",
            };
            json!({
                "attribute": m.attribute.name(),
                "id": m.id,
                "amount": m.amount,
                "operation": operation,
            })
        })
        .collect();
    Some(json!({
        "category": category,
        "color": info.color,
        "instantaneous": info.instantaneous,
        "attribute_modifiers": modifiers,
    }))
}

fn event(name: &str) -> Option<Value> {
    let qualified = if name.contains(':') {
        name.to_owned()
    } else {
        format!("minecraft:{name}")
    };
    let id = GAME_EVENT.id(&qualified)?;
    Some(json!({
        "notification_radius": game_event::notification_radius(id),
        "vibration_frequency": game_event::frequency(id),
    }))
}
