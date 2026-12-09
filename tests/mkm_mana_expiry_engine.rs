//! Expiring mana replacements change colors without replacing their spending receipts.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::mana_lots::{ManaRestrictionView, ManaSpellBonusView, Quality};
use rustmage_core::{cards::*, engine::*};

const BLACK_EXPIRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ExpiringManaBecomesBlack],
    }],
    ..CardRules::EMPTY
};

const RED_EXPIRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ExpiringManaBecomesRed],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn only_expiring_mana_changes_color_and_the_affected_players_choose_in_turn_order() {
    let black = Card::from_name("Bear Cub").unwrap();
    let red = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(black, &BLACK_EXPIRY), (red, &RED_EXPIRY)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.state.step = Step::BeginCombat;
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    game.state.players[opponent.index()].mana = [0, 1, 0, 0, 0, 0];
    let provider = spawn(&mut game, player, black, Zone::Battlefield);
    let other_color = spawn(&mut game, player, red, Zone::Battlefield);
    spawn(&mut game, opponent, black, Zone::Battlefield);
    let other_red = spawn(&mut game, opponent, red, Zone::Battlefield);

    let source = game.object_ref(provider);
    let restricted = [2, 0, 0, 0, 0, 0];
    game.add_mana(player, restricted);
    game.add_produced_mana_lot(
        player,
        restricted,
        Quality {
            restriction: ManaRestrictionView::CreatureSpells,
            spell_bonus: ManaSpellBonusView::Uncounterable,
            producer: Some(source),
            creature_source: true,
            ..Quality::ORDINARY
        },
    );
    let retained = [0, 0, 0, 0, 1, 0];
    game.add_mana(player, retained);
    game.add_produced_mana_lot(
        player,
        retained,
        Quality {
            retention: ManaRetention::Turn,
            ..Quality::ORDINARY
        },
    );
    game.retain_mana_color_until_cleanup(player, ChoiceColor::Red);
    game.add_combat_red(player, 2);

    let mut black_only = game.clone();
    black_only.move_object(other_color, Zone::Graveyard);
    pass_pair(&mut black_only);
    assert_eq!(black_only.actor(), Some(opponent));
    act(
        &mut black_only,
        Action::ChooseManaExpiryReplacement {
            color: ChoiceColor::Red,
        },
    );
    assert_eq!(
        black_only.state.players[player.index()].mana,
        [0, 0, 3, 3, 1, 0]
    );
    black_only.move_object(provider, Zone::Graveyard);
    black_only.move_object(other_red, Zone::Graveyard);
    black_only.clear_step_mana(true, true);
    assert_eq!(
        black_only.state.players[player.index()].mana,
        [0, 0, 0, 3, 1, 0]
    );

    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(player));
    assert_eq!(game.state.players[player.index()].mana, [2, 0, 0, 3, 1, 1]);
    let choose_black = Action::ChooseManaExpiryReplacement {
        color: ChoiceColor::Black,
    };
    let choose_red = Action::ChooseManaExpiryReplacement {
        color: ChoiceColor::Red,
    };
    reject(
        &mut game,
        Action::ChooseManaExpiryReplacement {
            color: ChoiceColor::Blue,
        },
    );
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose_black)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, choose_black);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.actor(), Some(opponent));
    act(&mut game, choose_red.clone());
    assert_eq!(game.state.step, Step::Attackers);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 3, 3, 1, 0]);
    assert_eq!(
        game.state.players[opponent.index()].mana,
        [0, 0, 0, 1, 0, 0]
    );
    assert_eq!(game.state.players[player.index()].combat_red_mana, 2);

    let lot = game.state.mana_lots.as_ref().unwrap().pools[player.index()]
        .iter()
        .find(|lot| lot.quality.producer == Some(source))
        .unwrap();
    assert_eq!(lot.amounts, [0, 0, 2, 0, 0, 0]);
    assert_eq!(lot.quality.restriction, ManaRestrictionView::CreatureSpells);
    assert_eq!(lot.quality.spell_bonus, ManaSpellBonusView::Uncounterable);
    assert!(lot.quality.creature_source);

    indexed.restore(&saved).unwrap();
    act(&mut indexed, choose_red.clone());
    act(&mut indexed, choose_red);
    assert_eq!(
        indexed.state.players[player.index()].mana,
        [0, 0, 0, 6, 1, 0]
    );
}

#[test]
fn competing_conversion_effects_make_no_choice_when_all_mana_is_retained() {
    let black = Card::from_name("Bear Cub").unwrap();
    let red = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(black, &BLACK_EXPIRY), (red, &RED_EXPIRY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.step = Step::BeginCombat;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 0];
    game.state.players[player.other().index()].mana = [0; 6];
    for card in [black, red] {
        spawn(&mut game, player, card, Zone::Battlefield);
    }
    game.add_combat_red(player, 2);
    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::Attackers);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 2, 0, 0]);
}
