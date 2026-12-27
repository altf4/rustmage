//! Shared Dominaria black and red rules.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const LOSS_PROTECTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantLoseGame],
    }],
    ..CardRules::EMPTY
};

const BOTH_RESTRICTIONS: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantLoseGameAndOpponentsCantWin],
    }],
    ..LOSS_PROTECTION
};

const WINNING_SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::WinGame]),
    ..CardRules::EMPTY
};

#[test]
fn loss_protection_allows_an_opponents_direct_win() {
    let both = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &LOSS_PROTECTION),
        (both, &BOTH_RESTRICTIONS),
        (Card::Shock, &WINNING_SPELL),
    ]);
    for winner in [Player::P0, Player::P1] {
        for (provider, permits_win) in [(Card::HillGiant, true), (both, false)] {
            let protected = winner.other();
            let mut game = scenario(winner);
            spawn(&mut game, protected, provider, Zone::Battlefield);
            game.state.players[protected.index()].life = 0;
            game.state_based_actions();
            assert_eq!(game.outcome(), None);
            let spell = spawn(&mut game, winner, Card::Shock, Zone::Hand);
            cast(&mut game, spell, None);
            settle(&mut game);
            assert_eq!(
                game.outcome(),
                permits_win.then_some(Outcome::Winner(winner))
            );
        }
    }
}

#[test]
fn loss_protection_applies_to_the_live_controller_and_actual_loss_event() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LOSS_PROTECTION)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);

    assert_eq!(game.allowed_game_losses([true, true]), [true, false],);

    let mut changed_control = game.clone();
    changed_control.change_controller(changed_control.object_ref(source), opponent);
    assert_eq!(
        changed_control.allowed_game_losses([true, true]),
        [false, true],
    );

    game.state.players[player.index()].poison_counters = 10;
    game.state_based_actions();
    assert_eq!(game.outcome(), None);
    game.move_object(source, Zone::Exile);
    game.state_based_actions();
    assert_eq!(game.outcome(), Some(Outcome::Winner(opponent)));
}
