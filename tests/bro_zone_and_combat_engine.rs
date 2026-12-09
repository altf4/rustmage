use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FOG: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventCombatDamageFromPowerAtMostThisTurn(3)],
    ),
    ..CardRules::EMPTY
};
const EXILE_TOKENS: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ExileTargetAndItsControllersSameNameTokens],
    ),
    ..CardRules::EMPTY
};
const EXILE_GRAVE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::ExileGraveyardRememberCount(PlayerSet::Targeted),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn combat_prevention_checks_creature_power_at_each_damage_event() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &FOG)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let fog = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, fog, None);
    settle(&mut game);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    for (pump, combat, preventable, expected_life) in [
        (0, true, true, 20),
        (1, true, true, 16),
        (0, false, true, 13),
        (0, true, false, 10),
    ] {
        game.state.objects[source as usize].growth.power = pump;
        let damage = DamageEvent {
            source: game.damage_source(source),
            target: Target::Player(player.other()),
            amount: 3 + pump,
            combat,
            preventable,
        };
        game.apply_damage_batch(&[damage]);
        game.advance_replacements(false);
        assert_eq!(
            game.state.players[player.other().index()].life,
            expected_life
        );
    }
}

#[test]
fn only_the_targets_controllers_tokens_share_in_its_exile() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &EXILE_TOKENS)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let target = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.change_controller(game.object_ref(target), other);
    let physical = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let groups = [Card::GrizzlyBears, Card::HillGiant].map(|token| TokenGroupView {
        token,
        amount: 1,
        tapped: false,
    });
    let recipes = groups.map(|group| Some(CopyRecipe::new(group.token)));
    let matching_controller = game.create_copy_groups_inner(other, &groups, &recipes, None);
    assert!(!game.advance_entries());
    let other_controller = game.create_copy_groups_inner(player, &groups, &recipes, None);
    assert!(!game.advance_entries());
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_ne!(
        game.object_view(matching_controller[0].card).zone,
        Zone::Battlefield
    );
    assert_eq!(
        game.object_view(matching_controller[1].card).zone,
        Zone::Battlefield
    );
    assert_eq!(
        game.object_view(other_controller[0].card).zone,
        Zone::Battlefield
    );
    assert_eq!(game.object_view(physical).zone, Zone::Battlefield);
}

#[test]
fn the_graveyard_exile_receipt_counts_only_the_chosen_players_actual_moves() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &EXILE_GRAVE)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let untouched = put(&mut game, player, "Island", Zone::Graveyard);
    let first = put(&mut game, other, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut game, other, "Forest", Zone::Graveyard);
    for _ in 0..2 {
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(other)));
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 22);
    }
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Exile);
    assert_eq!(game.object_view(untouched).zone, Zone::Graveyard);
}
