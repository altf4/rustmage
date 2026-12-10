//! Strict signed target power and exact, irrevocable source-controlled durations.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};
use support::*;

const STEAL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0, 0, 0, 0, 1, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 0, 1],
                generic: 1,
            },
        ]),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        })),
        program: &[Instruction::GainControlTargetsWhileSourceControlled],
    }],
    ..CardRules::EMPTY
};

const FIREBRAND: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::DefendingCreature,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        })),
        program: &[Instruction::PreventTargetsBlockingThisTurn],
    }],
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &STEAL),
        (Card::GrizzlyBears, &FIREBRAND),
    ])
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn kicked_trigger(game: &mut Game, actor: Player) -> CardId {
    let source = put(game, actor, "Bear Cub", Zone::Hand);
    act(game, Action::AnnounceCast { card: source });
    act(game, Action::ChooseKickerCosts { slots: 3 });
    pay(game);
    pass_pair(game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 4);
    assert_eq!(game.object_view(source).power, 6);
    source
}

#[test]
fn the_entry_trigger_checks_live_powers_then_changes_only_control() {
    let _rules = rules();
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let equal = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        game.state.objects[equal as usize].growth.power = 3;
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let source = kicked_trigger(&mut game, player);
        reject(&mut game, target(equal));
        reject(&mut game, target(land));
        reject(&mut game, target(source));
        let choice = target(creature);
        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());

        let mut too_large = game.clone();
        too_large.state.objects[creature as usize].growth.power = 3;
        settle(&mut too_large);
        assert_eq!(too_large.object_view(creature).controller, opponent);
        assert!(too_large.observe(player).source_linked_effects.is_none());

        let mut source_shrank = game.clone();
        source_shrank.state.objects[source as usize].growth.power = -3;
        settle(&mut source_shrank);
        assert_eq!(source_shrank.object_view(creature).controller, opponent);

        settle(&mut game);
        let affected = game.object_ref(creature);
        assert_eq!(game.object_view(creature).controller, player);
        let row = game.observe(player).source_linked_effects.unwrap()[0];
        assert_eq!(
            row.kind,
            SourceLinkedEffectKind::ControlWhileSourceControlled
        );
        assert_eq!(row.recipient, affected);
        assert_eq!(row.source, game.object_ref(source));
        game.state.objects[creature as usize].growth.power = 8;
        game.state.objects[creature as usize].summoning_sick = false;
        assert_eq!(game.object_view(creature).controller, player);
        assert!(game.can_declare_attacker(player, creature));

        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), checkpoint);
        assert_eq!(indexed.object_view(creature).controller, opponent);
    }
}

#[test]
fn loss_of_the_exact_source_ends_or_prevents_control_through_phasing_and_reacquisition() {
    let _rules = rules();
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let source = kicked_trigger(&mut game, player);
    let source_ref = game.object_ref(source);
    act(&mut game, target(creature));
    let mut lost_before = game.clone();
    for controller in [opponent, player] {
        lost_before.record_control(source_ref, controller, None);
    }
    assert_eq!(lost_before.object_view(source).controller, player);
    settle(&mut lost_before);
    assert_eq!(lost_before.object_view(creature).controller, opponent);
    assert!(lost_before.observe(player).source_linked_effects.is_none());

    let mut left_before = game.clone();
    left_before.move_object(source, Zone::Graveyard);
    settle(&mut left_before);
    assert_eq!(left_before.object_view(creature).controller, opponent);

    let mut phased_before = game.clone();
    phased_before.phase_out_batch(&[source]);
    phased_before.phase_in_for_untap(player);
    assert_eq!(phased_before.object_ref(source), source_ref);
    settle(&mut phased_before);
    assert_eq!(phased_before.object_view(creature).controller, opponent);

    settle(&mut game);
    let stolen = game.snapshot();
    let affected = game.object_ref(creature);
    game.phase_out_batch(&[source]);
    assert_eq!(game.object_view(creature).controller, opponent);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(source), source_ref);
    assert_eq!(game.object_view(creature).controller, opponent);
    assert!(game.observe(player).source_linked_effects.is_none());

    game.restore(&stolen).unwrap();
    game.phase_out_batch(&[creature]);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(creature), affected);
    assert_eq!(game.object_view(creature).controller, player);
    game.phase_out_batch(&[creature]);
    game.record_control(source_ref, opponent, None);
    game.record_control(source_ref, player, None);
    game.phase_in_for_untap(opponent);
    assert_eq!(game.object_view(creature).zone, Zone::PhasedOut);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(creature), affected);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(creature).controller, opponent);
    assert!(game.observe(player).source_linked_effects.is_none());

    game.restore(&stolen).unwrap();
    game.move_object(creature, Zone::Hand);
    game.move_object(creature, Zone::Battlefield);
    assert_ne!(game.object_ref(creature), affected);
    assert_eq!(game.object_view(creature).controller, opponent);
    assert!(game.observe(player).source_linked_effects.is_none());
}

#[test]
fn an_attack_trigger_uses_signed_departure_power_and_the_frozen_defender() {
    let _rules = rules();
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let equal = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let friendly = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        game.state.objects[attacker as usize].growth.power = -5;
        game.state.objects[creature as usize].growth.power = -6;
        game.state.objects[equal as usize].growth.power = -5;
        game.state.objects[friendly as usize].growth.power = -6;
        game.state.pending = Pending::Attackers;
        game.state.step = Step::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        reject(&mut game, target(equal));
        reject(&mut game, target(friendly));
        act(&mut game, target(creature));

        let mut wrong_controller = game.clone();
        wrong_controller.record_control(wrong_controller.object_ref(creature), player, None);
        settle(&mut wrong_controller);
        wrong_controller.record_control(wrong_controller.object_ref(creature), opponent, None);
        assert!(wrong_controller.can_be_blocker(creature));

        let mut shrank_and_left = game.clone();
        shrank_and_left.state.objects[attacker as usize]
            .growth
            .power = -7;
        shrank_and_left.move_object(attacker, Zone::Graveyard);
        shrank_and_left.move_object(attacker, Zone::Battlefield);
        settle(&mut shrank_and_left);
        assert!(shrank_and_left.can_be_blocker(creature));

        game.state.objects[attacker as usize].growth.power = -4;
        game.state.objects[creature as usize].growth.power = -5;
        game.phase_out_batch(&[attacker]);
        settle(&mut game);
        assert!(!game.can_be_blocker(creature));
        game.state.objects[creature as usize].growth.power = 7;
        assert!(!game.can_be_blocker(creature));
        assert!(game.can_be_blocker(equal));
    }
}
