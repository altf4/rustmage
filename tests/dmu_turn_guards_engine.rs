//! Turn guards use completed events and the state of the event's participants.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const NON_SKELETON_DIED: ActivationGuard =
    ActivationGuard::ControlledNonSkeletonCreatureDiedThisTurn;
const ACTIVATION: ActivatedAbility = ActivatedAbility {
    guard: NON_SKELETON_DIED,
    origin: ActivationOrigin::Graveyard,
    cost: ActivationCost {
        colored: [0, 0, 1, 0, 0, 0],
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::ReturnSourceToBattlefield { tapped: true }],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const RETURNS: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ACTIVATION],
    ..CardRules::EMPTY
};
const SACRIFICE_MANA: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 0, 1,
        ]))],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
const GUARDED_MANA: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 1, 0, 0, 0,
        ]))],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
const DISCARD_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::AnyPlayerDiscardedThisTurn,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn announce(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn mana(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production,
    }
}

#[test]
fn death_history_uses_last_controller_and_subtype_and_resets_next_turn() {
    let skeleton = Card::from_name("Reassembling Skeleton").unwrap();
    let _rules = fixture_rules::activate(&[(skeleton, &RETURNS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, skeleton, Zone::Hand);
        let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let allied_skeleton = put(&mut game, player, "Skeleton Archer", Zone::Battlefield);
        let allied_bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let borrowed = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.move_object(rival, Zone::Graveyard);
        game.move_object(allied_skeleton, Zone::Graveyard);
        game.move_object(allied_bear, Zone::Exile);
        let saved = game.snapshot();

        let mut unqualified = game.clone();
        unqualified.move_object(source, Zone::Graveyard);
        reject(&mut unqualified, announce(source));

        game.record_control(game.object_ref(borrowed), player, None);
        game.move_object(borrowed, Zone::Graveyard);
        assert_eq!(game.object_view(borrowed).owner, player.other());
        game.move_object(source, Zone::Graveyard);
        let qualified = game.snapshot();
        let action = announce(source);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        pay(&mut game);
        settle(&mut game);
        assert!(game.object_view(source).tapped);
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        indexed.restore(&qualified).unwrap();
        indexed.begin_turn();
        indexed.state.step = Step::Main1;
        indexed.state.pending = Pending::Priority;
        indexed.state.priority = player;
        indexed.state.players[player.index()].mana = [8; 6];
        reject(&mut indexed, action.clone());
        indexed.restore(&saved).unwrap();
        indexed.move_object(source, Zone::Graveyard);
        reject(&mut indexed, action);
    }
}

#[test]
fn a_previous_death_must_actually_enable_the_graveyard_source() {
    let skeleton = Card::from_name("Reassembling Skeleton").unwrap();
    let _rules = fixture_rules::activate(&[
        (skeleton, &GUARDED_MANA),
        (Card::HillGiant, &SACRIFICE_MANA),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let producer = spawn(&mut game, player, skeleton, Zone::Graveyard);
        let fodder = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, "Disfigure", Zone::Hand);
        game.state.players[player.index()].mana = [0; 6];
        let black = mana(producer, [0, 0, 1, 0, 0, 0]);
        reject(&mut game, black.clone());

        let mut redirected = game.clone();
        put(&mut redirected, player, "Rest in Peace", Zone::Battlefield);
        reject(&mut redirected, Action::AnnounceCast { card: spell });

        reject(&mut game, Action::AnnounceCast { card: spell });
        act(&mut redirected, mana(fodder, [0, 0, 0, 0, 0, 1]));
        reject(&mut redirected, black.clone());
        act(&mut game, mana(fodder, [0, 0, 0, 0, 0, 1]));
        assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
        act(&mut game, black);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(producer).zone, Zone::Exile);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn end_step_observes_a_discard_by_either_player_before_the_observer_entered() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DISCARD_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        for discarder in [player, player.other()] {
            let mut game = scenario(discarder);
            put(&mut game, player, "Rest in Peace", Zone::Battlefield);
            let card = put(&mut game, discarder, "Forest", Zone::Hand);
            let observer = put(&mut game, player, "Hill Giant", Zone::Hand);
            let saved = game.snapshot();

            game.discard_batch(&[card], None);
            assert_eq!(game.object_view(card).zone, Zone::Exile);
            game.move_object(observer, Zone::Battlefield);
            game.begin_step(Step::End);
            game.prepare_triggers();
            assert_eq!(game.state.stack.len(), 1);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
            game.begin_turn();
            game.begin_step(Step::End);
            game.prepare_triggers();
            assert!(game.state.stack.is_empty());

            game.restore(&saved).unwrap();
            game.move_object(card, Zone::Graveyard);
            game.move_object(observer, Zone::Battlefield);
            game.begin_step(Step::End);
            game.prepare_triggers();
            assert!(game.state.stack.is_empty());
            let late = put(&mut game, discarder, "Forest", Zone::Hand);
            game.discard_batch(&[late], None);
            game.prepare_triggers();
            assert!(game.state.stack.is_empty());
        }
    }
}
