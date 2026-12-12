use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FLASH_SORCERY: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::FlashWithGraveyardManaValues(5)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const DEFICIT_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::ControllerLifeBelowStarting,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const DISCOUNTED_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, DEFICIT_DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[DEFICIT_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn flash_uses_distinct_graveyard_mana_values_and_is_a_stack_characteristic() {
    let definition = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &FLASH_SORCERY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.active = player.other();
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };

    for card in [
        "Forest",
        "Opt",
        "Grizzly Bears",
        "Bear Cub",
        "Inspiring Overseer",
    ] {
        put(&mut game, player, card, Zone::Graveyard);
    }
    put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    reject(&mut game, announce.clone());
    let fifth_value = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    act(&mut game, announce);
    pay(&mut game);
    assert!(game.keywords(spell).contains(Keywords::FLASH));
    game.move_object(fifth_value, Zone::Exile);
    assert!(!game.keywords(spell).contains(Keywords::FLASH));
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn cost_reduction_uses_current_life_deficit_and_keeps_the_colored_cost() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &DISCOUNTED_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Hill Giant", Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };

    game.state.players[player.index()].life = 18;
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut game, announce.clone());
    game.state.players[player.index()].life = 17;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut game, announce.clone());

    game.state.players[player.index()].life = 22;
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 3];
    assert!(game.legal_actions().contains(&announce));
    game.state.players[player.index()].life = 17;
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    act(&mut game, announce);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}
