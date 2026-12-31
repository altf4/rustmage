//! Live Aura scaling uses the correct controller, recipients and attachment types.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const GLEAM: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached(
                StatValue::ControlledCreatureCountersExceptEnchanted(CounterKind::PlusOne),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};

const ARTISAN: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(StatValue::SourceAuraCount, 2, 2),
        )],
    }],
    ..CardRules::EMPTY
};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    ..CardRules::EMPTY
};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    ..CardRules::EMPTY
};

#[test]
fn attached_counter_bonus_uses_aura_controller_and_excludes_bearer_and_other_kinds() {
    let aura_card = Card::from_name("Ethereal Armor").unwrap();
    let _fixture = fixture_rules::activate(&[(aura_card, &GLEAM)]);
    let controller = Player::P0;
    let opponent = controller.other();
    let mut game = scenario(controller);
    let bearer = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let friendly = put(&mut game, controller, "Bear Cub", Zone::Battlefield);
    let unfriendly = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, controller, "Forest", Zone::Battlefield);
    let mut friendly_counters = Counters::of(CounterKind::PlusOne, 2);
    friendly_counters.add(CounterKind::Lore, 4);
    game.set_counters(friendly, friendly_counters);
    game.set_counters(unfriendly, Counters::of(CounterKind::PlusOne, 5));
    game.set_counters(land, Counters::of(CounterKind::PlusOne, 5));
    game.set_counters(bearer, Counters::of(CounterKind::PlusOne, 1));
    let aura = spawn(&mut game, controller, aura_card, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (6, 6));

    let enchanted = game.object_ref(bearer);
    game.change_controller(enchanted, controller);
    assert_eq!(stats(&game, bearer), (6, 6));

    let enchantment = game.object_ref(aura);
    game.change_controller(enchantment, opponent);
    assert_eq!(stats(&game, bearer), (9, 9));

    game.move_exact_source_aura(enchantment, game.object_ref(unfriendly));
    assert_eq!(stats(&game, bearer), (4, 4));
    assert_eq!(stats(&game, unfriendly), (7, 7));
}

#[test]
fn aura_only_bonus_counts_attached_auras_of_both_players_and_ignores_equipment() {
    let creature = Card::from_name("Air Elemental").unwrap();
    let aura_card = Card::from_name("Curious Obsession").unwrap();
    let gear_card = Card::from_name("Short Sword").unwrap();
    let _fixture = fixture_rules::activate(&[
        (creature, &ARTISAN),
        (aura_card, &AURA),
        (gear_card, &EQUIPMENT),
    ]);
    let controller = Player::P0;
    let mut game = scenario(controller);
    let bearer = spawn(&mut game, controller, creature, Zone::Battlefield);
    let bearer_ref = game.object_ref(bearer);
    let first = spawn(&mut game, controller, aura_card, Zone::Battlefield);
    let second = spawn(&mut game, controller.other(), aura_card, Zone::Battlefield);
    let gear = spawn(&mut game, controller, gear_card, Zone::Battlefield);
    game.state.objects[gear as usize].attached_to = Some(bearer_ref);
    assert_eq!(stats(&game, bearer), (2, 3));
    game.state.objects[first as usize].attached_to = Some(bearer_ref);
    game.state.objects[second as usize].attached_to = Some(bearer_ref);
    assert_eq!(stats(&game, bearer), (6, 7));
    game.move_object(second, Zone::Exile);
    assert_eq!(stats(&game, bearer), (4, 5));
}
