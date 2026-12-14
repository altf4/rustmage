use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const UNTAP_WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesUntapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

const UNTAP_SPELL: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Untap]),
    ..CardRules::EMPTY
};

const LOYALTY_WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LoyaltyAbilityActivatedOfPlaneswalkerSubtype("Chandra"),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(-1),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_real_untap_triggers_once_after_stun_and_also_at_the_turn_step() {
    let watcher = Card::from_name("Bear Cub").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &UNTAP_WATCHER), (opt, &UNTAP_SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, watcher, Zone::Battlefield);
    game.state.objects[source as usize].tapped = true;
    game.add_counter(source, CounterKind::Stun, 1);
    for (tapped, gained) in [(true, 0), (false, 1), (false, 1)] {
        let spell = spawn(&mut game, player, opt, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(source)));
        settle(&mut game);
        assert_eq!(game.object_view(source).tapped, tapped);
        assert_eq!(
            game.state.players[player.index()].life,
            STARTING_LIFE + gained
        );
    }

    let mut next = scenario(player.other());
    let source = spawn(&mut next, player, watcher, Zone::Battlefield);
    next.state.objects[source as usize].tapped = true;
    next.state.step = Step::End;
    for _ in 0..6 {
        if next.state.active == player && next.state.step == Step::Upkeep {
            break;
        }
        act(&mut next, Action::Pass);
    }
    assert_eq!(next.state.step, Step::Upkeep);
    assert!(!next.object_view(source).tapped);
    assert_eq!(next.state.stack.len(), 1);
    settle(&mut next);
    assert_eq!(next.state.players[player.index()].life, STARTING_LIFE + 1);
}

#[test]
fn only_the_controllers_chandra_activation_triggers_even_at_last_loyalty() {
    let watcher = Card::from_name("Bear Cub").unwrap();
    let chandra = Card::from_name("Chandra, Hope's Beacon").unwrap();
    let other_walker = Card::from_name("The Eternal Wanderer").unwrap();
    let _rules = fixture_rules::activate(&[
        (watcher, &LOYALTY_WATCHER),
        (chandra, &WALKER),
        (other_walker, &WALKER),
    ]);
    let player = Player::P0;
    for (card, caster, expected_gain) in [
        (chandra, player, 3),
        (other_walker, player, 2),
        (chandra, player.other(), 0),
    ] {
        let mut game = scenario(caster);
        spawn(&mut game, player, watcher, Zone::Battlefield);
        let source = spawn(&mut game, caster, card, Zone::Battlefield);
        game.set_counters(source, Counters::of(CounterKind::Loyalty, 1));
        let announce = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let before = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == announce)
            .unwrap();
        let mut branch = game.clone();
        branch.apply_index(caster, game.revision(), index).unwrap();
        act(&mut game, announce);
        assert_eq!(branch.snapshot(), game.snapshot());
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(
            game.state.players[player.index()].life,
            STARTING_LIFE + expected_gain
        );
        game.restore(&before).unwrap();
        assert_eq!(game.state.players[player.index()].life, STARTING_LIFE);
    }
}
