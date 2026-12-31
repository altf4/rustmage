use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const REGENT: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentTargetsControlledPermanentOfSubtype("Dragon"),
        &[Instruction::DamagePlayers(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(3),
        )],
    )],
    ..CardRules::EMPTY
};

const TARGETS_TWICE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::CREATURE); 2]),
        &[Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};

fn resolve_observers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    settle(game);
}

#[test]
fn a_hostile_spell_triggers_once_per_distinct_dragon_acquired_across_target_groups() {
    let regent = Card::from_name("Shivan Dragon").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(regent, &REGENT), (spell, &TARGETS_TWICE)]);
    let caster = Player::P1;
    let player = caster.other();
    for (target_belongs_to_player, distinct, life) in
        [(true, true, 15), (true, false, 18), (false, true, 21)]
    {
        let mut game = scenario(caster);
        spawn(&mut game, player, regent, Zone::Battlefield);
        let owner = if target_belongs_to_player {
            player
        } else {
            caster
        };
        let first = put(&mut game, owner, "Sparktongue Dragon", Zone::Battlefield);
        let second = if distinct {
            put(&mut game, owner, "Sparktongue Dragon", Zone::Battlefield)
        } else {
            first
        };
        let spell = spawn(&mut game, caster, spell, Zone::Hand);
        announce(
            &mut game,
            spell,
            &[Target::Card(first), Target::Card(second)],
        );
        resolve_observers(&mut game);
        assert_eq!(game.state.players[caster.index()].life, life);
        assert_eq!(game.state.players[player.index()].life, 20);
    }
}

#[test]
fn a_hostile_activation_freezes_the_acting_player_even_after_control_and_source_change() {
    let regent = Card::from_name("Shivan Dragon").unwrap();
    let _rules = fixture_rules::activate(&[(regent, &REGENT)]);
    let caster = Player::P0;
    let player = caster.other();
    let mut game = scenario(caster);
    let observer = spawn(&mut game, player, regent, Zone::Battlefield);
    let pinger = put(&mut game, caster, "Prodigal Pyromancer", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: pinger,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(observer),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.state.stack.len(), 2);
    game.state.stack[0].controller = player;
    game.move_object(observer, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[caster.index()].life, 17);
    assert_eq!(game.state.players[player.index()].life, 20);
}
