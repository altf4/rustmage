//! Aether Revolt terminal replacement and simultaneous game-loss events.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ANGEL: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceGameLossWithExileAndStartingLife],
    }],
    ..CardRules::EMPTY
};

fn angel() -> Card {
    Card::from_name("Serra Angel").unwrap()
}

#[test]
fn a_live_permanent_replaces_lethal_life_loss_and_exiles_itself() {
    let _rules = fixture_rules::activate(&[(angel(), &ANGEL)]);
    let attacker = Player::P0;
    let affected = attacker.other();
    let mut game = scenario(attacker);
    let source = put(&mut game, affected, "Serra Angel", Zone::Battlefield);
    let before = game.object_ref(source);
    game.state.players[affected.index()].life = 2;
    let spell = put(&mut game, attacker, "Shock", Zone::Hand);

    cast(&mut game, spell, Some(Target::Player(affected)));
    settle(&mut game);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.state.players[affected.index()].life, 20);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_ne!(game.object_ref(source), before);
}
