use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TOKEN: Card = Card::from_catalogue_id(5328);
const SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::PreventNextTargetCombatDamageToPlayersForTokens(TOKEN)],
    ),
    ..CardRules::EMPTY
};
const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleCreatureDamage;
const DOUBLE_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn damage(game: &Game, source: CardId, target: Target, amount: i128, combat: bool) -> DamageEvent {
    DamageEvent {
        source: game.damage_source(source),
        target,
        amount,
        combat,
        preventable: true,
    }
}

fn install(game: &mut Game, player: Player, attacker: CardId) {
    let effect = put(game, player, "Shock", Zone::Hand);
    cast(game, effect, Some(Target::Card(attacker)));
    settle(game);
    assert_eq!(game.object_view(effect).zone, Zone::Graveyard);
}

fn hits(game: &mut Game, events: &[DamageEvent]) {
    game.apply_damage_batch(events);
    game.advance_replacements(true);
}

fn tokens(game: &Game, player: Player) -> usize {
    game.observe(player)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.controller == player && object.card == TOKEN
        })
        .count()
}

#[test]
fn combat_prevention_counts_all_actual_packets_from_the_exact_source_and_then_expires() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &SHIELD)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let attacker = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let other = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let defender = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        install(&mut game, player, attacker);
        let noncombat = damage(&game, attacker, Target::Player(player), 1, false);
        let combat_to_object = damage(&game, attacker, Target::Card(defender), 1, true);
        let unrelated = damage(&game, other, Target::Player(player), 1, true);
        hits(&mut game, &[noncombat, combat_to_object, unrelated]);
        assert_eq!(tokens(&game, player), 0);
        assert_eq!(game.state.players[player.index()].life, 18);
        assert_eq!(game.state.objects[defender as usize].damage, 1);
        assert!(game.observe(player).chosen_source_shields.is_some());

        let first = damage(&game, attacker, Target::Player(player), 2, true);
        let second = damage(&game, attacker, Target::Player(opponent), 1, true);
        hits(&mut game, &[first, second]);
        assert_eq!(game.state.players[player.index()].life, 18);
        assert_eq!(game.state.players[opponent.index()].life, 20);
        assert_eq!(tokens(&game, player), 6);
        assert_eq!(tokens(&game, opponent), 0);
        assert!(game.observe(player).chosen_source_shields.is_none());
        hits(&mut game, &[first]);
        assert_eq!(game.state.players[player.index()].life, 16);

        game.give_priority();
        install(&mut game, player, attacker);
        game.move_object(attacker, Zone::Exile);
        game.move_object(attacker, Zone::Battlefield);
        let reentered = damage(&game, attacker, Target::Player(player), 2, true);
        hits(&mut game, &[reentered]);
        assert_eq!(game.state.players[player.index()].life, 14);
        assert_eq!(tokens(&game, player), 6);
        game.begin_step(Step::EndCombat);
        game.give_priority();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.observe(player).chosen_source_shields.is_none());
    }
}

#[test]
fn affected_player_orders_damage_changes_and_receipts_restore_with_raw_or_indexed_actions() {
    let enchantment = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &SHIELD), (enchantment, &DOUBLE_RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    spawn(&mut game, player.other(), enchantment, Zone::Battlefield);
    install(&mut game, player, attacker);
    let event = damage(&game, attacker, Target::Player(player), 2, true);
    hits(&mut game, &[event]);
    let raw_actions = game.legal_actions();
    let (index, double) = raw_actions
        .iter()
        .enumerate()
        .find(|(_, action)| matches!(action, Action::ChooseReplacement { .. }))
        .unwrap();
    let saved = game.snapshot();
    let mut branch = game.clone();
    branch.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, double.clone());
    assert_eq!(game.snapshot(), branch.snapshot());
    assert_eq!(tokens(&game, player), 4);
    assert_eq!(game.state.players[player.index()].life, 20);

    branch.restore(&saved).unwrap();
    choose(&mut branch, |action| {
        matches!(
            action,
            Action::ChooseDamagePrevention {
                prevention: DamagePreventionKind::CombatSourceForTokens(_),
                ..
            }
        )
    });
    assert_eq!(tokens(&branch, player), 2);
    assert_eq!(branch.state.players[player.index()].life, 20);
}
