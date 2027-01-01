//! Converts the pets, robots, crates, door and their rules (`docs/DATA_FORMAT.md` § 15).

use crate::data::convert::{Ctx, hours, seconds, units};
use crate::data::defs::{
    ByLevel, CrateDef, CrateRulesDef, Guarantee, ItemData, PetBonus, RobotDef, RobotExploreDef,
    RobotRulesDef,
};
use crate::data::raw::{
    RawCrate, RawCratesRules, RawDoor, RawPet, RawPetBonus, RawRobot, RawRobotsRules,
};
use crate::error::DataErrorKind;
use crate::units::Milli;

/// Converts the `pet` block of an item.
pub(super) fn pet(ctx: &mut Ctx<'_>, raw: &RawPet) -> Option<ItemData> {
    let [low, high] = &raw.value;
    let min = ctx.fraction("pet.value[0]", low);
    let max = ctx.fraction("pet.value[1]", high);
    let (min, max) = (min?, max?);
    if min > max {
        let (min, max) = (min.as_bp(), max.as_bp());
        ctx.error("pet.value", DataErrorKind::InvalidRange { min, max });
        return None;
    }
    Some(ItemData::Pet {
        bonus: pet_bonus(raw.bonus),
        min,
        max,
        sprite: raw.sprite.clone(),
    })
}

const fn pet_bonus(raw: RawPetBonus) -> PetBonus {
    match raw {
        RawPetBonus::XpGain => PetBonus::XpGain,
        RawPetBonus::MaxHealth => PetBonus::MaxHealth,
        RawPetBonus::ProductionSpeed => PetBonus::ProductionSpeed,
        RawPetBonus::CraftingSpeed => PetBonus::CraftingSpeed,
        RawPetBonus::TrainingSpeed => PetBonus::TrainingSpeed,
        RawPetBonus::Damage => PetBonus::Damage,
        RawPetBonus::DamageResist => PetBonus::DamageResist,
        RawPetBonus::ExploreFind => PetBonus::ExploreFind,
        RawPetBonus::ExploreCells => PetBonus::ExploreCells,
        RawPetBonus::ReturnSpeed => PetBonus::ReturnSpeed,
        RawPetBonus::RadiationResist => PetBonus::RadiationResist,
        RawPetBonus::ChildRarity => PetBonus::ChildRarity,
    }
}

/// Converts one robot.
pub(super) fn robot(ctx: &mut Ctx<'_>, raw: &RawRobot) -> Option<RobotDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let rarity = ctx.id("rarity", &raw.rarity);
    for (field, value) in [
        ("health", raw.health),
        ("collect_interval_seconds", raw.collect_interval_seconds),
    ] {
        if value == 0 {
            ctx.error(field, DataErrorKind::ZeroValue);
        }
    }
    let combat_dps = ctx.quantity("combat_dps", &raw.combat_dps);
    let explore = raw.explore.map(|explore| {
        let [min, max] = explore.cells;
        if min > max {
            ctx.error("explore.cells", DataErrorKind::InvalidRange { min, max });
        }
        if explore.max_hours == 0 {
            ctx.error("explore.max_hours", DataErrorKind::ZeroValue);
        }
        RobotExploreDef {
            cells_min: min,
            cells_max: max.max(min),
            max_time: hours(explore.max_hours),
        }
    });
    Some(RobotDef {
        id: id?,
        name_key: raw.name_key.clone(),
        rarity: rarity?,
        health: units(raw.health),
        collect_interval: seconds(raw.collect_interval_seconds),
        combat_dps: combat_dps?,
        repair_cost: units(raw.repair_cost),
        explore,
        sprite: raw.sprite.clone(),
    })
}

/// Converts one crate.
pub(super) fn supply_crate(ctx: &mut Ctx<'_>, raw: &RawCrate) -> Option<CrateDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    if raw.cards == 0 {
        ctx.error("cards", DataErrorKind::ZeroValue);
    }
    let table = ctx.id("table", &raw.table);
    let guaranteed = match &raw.guaranteed {
        Some(guarantee) => Some(Guarantee {
            min_rank: guarantee.min_rank,
            table: ctx.id("guaranteed.table", &guarantee.table)?,
        }),
        None => None,
    };
    Some(CrateDef {
        id: id?,
        name_key: raw.name_key.clone(),
        icon: raw.icon.clone(),
        cards: raw.cards,
        table: table?,
        guaranteed,
    })
}

/// Converts the `door` of a room.
pub(super) fn door(ctx: &mut Ctx<'_>, raw: &RawDoor) -> Option<ByLevel<Milli>> {
    for (index, &health) in raw.health.iter().enumerate() {
        if health == 0 {
            let field = format!("door.health[{index}]");
            ctx.error(&field, DataErrorKind::ZeroValue);
        }
    }
    ctx.levels("door.health", &raw.health, units)
}

/// Converts `rules.robots`.
pub(super) fn robot_rules(raw: RawRobotsRules) -> RobotRulesDef {
    RobotRulesDef {
        max_count: raw.max_count,
        fallback: units(raw.robot_fallback_cells),
    }
}

/// Converts `rules.crates`.
pub(super) fn crate_rules(raw: RawCratesRules) -> CrateRulesDef {
    CrateRulesDef {
        resident_fallback: units(raw.resident_fallback_cells),
    }
}
