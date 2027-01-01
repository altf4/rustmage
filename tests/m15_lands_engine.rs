//! Layer-four provider dependencies, intrinsic mana and landwalk.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ALL_BASIC: CardRules = CardRules {
    effect: Effect::Land,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::ControlledLandsAllBasicTypes],
    }],
    ..CardRules::EMPTY
};

const SET_TYPE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(LAND_KIND)),
        &[Instruction::SetFixedBasicLandTypeUntilCleanup(
            BasicLandType::Mountain,
        )],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn intrinsic(game: &Game, card: CardId, kind: BasicLandType) -> Action {
    let mut production = [0; 6];
    production[kind.index()] = 1;
    Action::TapGrantedMana {
        card,
        grantor: game.object_ref(card),
        production,
    }
}

#[test]
fn a_local_land_setter_suppresses_the_providers_other_land_grants_until_cleanup() {
    let _rules = fixture_rules::activate(&[
        (named("Fabled Passage"), &ALL_BASIC),
        (named("Opt"), &SET_TYPE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Fabled Passage", Zone::Battlefield);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    let blue = intrinsic(&game, forest, BasicLandType::Island);
    assert!(game.legal_actions().contains(&blue));
    cast(&mut game, spell, Some(Target::Card(source)));
    settle(&mut game);
    assert!(game.has_subtype(source, "Mountain"));
    assert!(!game.printed_abilities_available(source));
    assert!(!game.has_subtype(forest, "Island"));
    reject(&mut game, blue.clone());
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(game.has_subtype(forest, "Island"));
    assert!(game.printed_abilities_available(source));
}
