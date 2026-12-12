//! An intrinsic graveyard alternative has its own permission and price.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PRINTED_ALTERNATIVE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        self_graveyard_alternative_mana: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const ORDINARY_PERMISSION: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayFromGraveyardDuringOwnTurn],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_intrinsic_alternative_uses_its_own_cost_alongside_an_independent_ordinary_cast() {
    let bear = Card::GrizzlyBears;
    let provider = Card::from_name("Doubling Season").unwrap();
    let _rules = fixture_rules::activate(&[
        (bear, &PRINTED_ALTERNATIVE),
        (provider, &ORDINARY_PERMISSION),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = spawn(&mut game, player, bear, Zone::Graveyard);
    let alternative = Action::AnnounceGraveyardAdditionalCosts { card };
    let ordinary = Action::AnnounceCast { card };

    let green = [0, 0, 0, 0, 1, 1];
    let white = [1, 0, 0, 0, 0, 2];
    game.state.players[player.index()].mana = green;
    reject(&mut game, ordinary.clone());
    reject(&mut game, alternative.clone());

    let mut independently_granted = game.clone();
    spawn(
        &mut independently_granted,
        player,
        provider,
        Zone::Battlefield,
    );
    act(&mut independently_granted, ordinary);
    act(
        &mut independently_granted,
        Action::PayCosts { payment: green },
    );
    settle(&mut independently_granted);
    assert!(independently_granted.on_battlefield(card));

    game.state.players[player.index()].mana = white;
    let mut upkeep = game.clone();
    upkeep.begin_step(Step::Upkeep);
    reject(&mut upkeep, alternative.clone());
    act(&mut game, alternative);
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    act(&mut game, Action::PayCosts { payment: white });
    settle(&mut game);
    assert!(game.on_battlefield(card));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}
