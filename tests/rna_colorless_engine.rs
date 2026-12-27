use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ALL_CONTROLLED_MULTICOLORED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledMulticoloredCreatureBonus {
            other: false,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn all_controlled_multicolored_creatures_include_a_qualifying_source() {
    let multicolored = Card::from_name("Rienne, Angel of Rebirth").unwrap();
    let _scope = fixture_rules::activate(&[(multicolored, &ALL_CONTROLLED_MULTICOLORED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, multicolored, Zone::Battlefield);
    let other = put(&mut game, player, "Dreadhorde Butcher", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Dreadhorde Butcher",
        Zone::Battlefield,
    );
    let monocolored = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(
        game.stats(source),
        Stats {
            power: 3,
            toughness: 3
        }
    );
    assert_eq!(
        game.stats(other),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        game.stats(opposing),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    assert_eq!(
        game.stats(monocolored),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    game.move_object(source, Zone::Graveyard);
    assert_eq!(
        game.stats(other),
        Stats {
            power: 1,
            toughness: 1
        }
    );
}

const WRATH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyCreaturesRememberControllers,
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::RememberedControllerCount,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
const RAMPAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyKindsRememberControllers(16 | 32),
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(5254)),
        ],
    ),
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};

#[test]
fn destruction_counts_a_token_and_a_stolen_creature_for_their_prior_controller() {
    let wrath = Card::from_name("Depopulate").unwrap();
    let indestructible = Card::from_name("Bear Cub").unwrap();
    let _scope =
        fixture_rules::activate(&[(wrath, &WRATH), (indestructible, &INDESTRUCTIBLE_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let token = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(5254),
        Zone::Battlefield,
    );
    let stolen = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let lost = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let survivor = spawn(&mut game, player, indestructible, Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), player);
    game.change_controller(game.object_ref(lost), player.other());
    put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    let life = game.state.players[player.index()].life;
    let spell = spawn(&mut game, player, wrath, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, life + 2);
    assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    assert_eq!(game.object_view(lost).zone, Zone::Exile);
    assert!(!game.on_battlefield(token));
}

#[test]
fn kind_destruction_counts_redirected_moves_before_creating_by_controller() {
    let rampage = Card::from_name("Depopulate").unwrap();
    let indestructible = Card::from_name("Candy Trail").unwrap();
    let _scope = fixture_rules::activate(&[
        (rampage, &RAMPAGE),
        (indestructible, &INDESTRUCTIBLE_ARTIFACT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let replacement = put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    let survivor = spawn(&mut game, player.other(), indestructible, Zone::Battlefield);
    let unrelated = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player, rampage, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    for card in [doubler, bow, replacement] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    for card in [survivor, unrelated] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
    assert_eq!(game.controlled_token_ids(player).count(), 2);
    assert_eq!(game.controlled_token_ids(player.other()).count(), 1);
}
