//! Exact until-leaves returns set up independent, nontargeted delayed triggers.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EXILE_AND_WATCH: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec {
                min: 0,
                max: 2,
                rule: TargetRule::Grouped {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::CREATURE,
                        predicate: &TargetPredicate::OtherThanSource,
                    },
                    constraint: TargetGroupConstraint::DifferentControllers,
                },
            }),
            program: &[Instruction::ExileUntilSourceLeaves(
                ExileFollowUp::ReturnTrigger(1),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersOnEventPermanent {
                kind: CounterKind::PlusOne,
                amount: 2,
            }],
        },
    ],
    ..CardRules::EMPTY
};

fn enter_source(game: &mut Game, player: Player) -> CardId {
    let source = put(game, player, "Grizzly Bears", Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    source
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn finish_exile(game: &mut Game, cards: &[CardId]) {
    for &card in cards {
        act(game, target(card));
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pass_pair(game);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn returns_immediately_under_owners_and_the_original_controller_gets_the_trigger() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE_AND_WATCH)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let same_controller = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.change_controller(game.object_ref(friend), player.other());
        game.change_controller(game.object_ref(enemy), player);
        let source = enter_source(&mut game, player);
        reject(&mut game, target(source));

        let mut decline = game.clone();
        finish_exile(&mut decline, &[]);
        assert_eq!(decline.object_view(friend).zone, Zone::Battlefield);
        assert!(decline.state.exile_links.is_empty());

        act(&mut game, target(enemy));
        reject(&mut game, target(same_controller));
        finish_exile(&mut game, &[friend]);
        for id in [friend, enemy] {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        }

        let original = game.object_ref(source);
        let saved = game.snapshot();
        game.change_controller(original, player.other());
        game.blank_and_grant_haste(original, original);
        game.move_object(source, Zone::Graveyard);
        // Both cards are already back before triggered abilities use the stack.
        assert_eq!(game.object_view(friend).zone, Zone::Battlefield);
        assert_eq!(game.object_view(friend).controller, player);
        assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
        assert_eq!(game.object_view(enemy).controller, player.other());
        assert_eq!(game.object_view(friend).counters.plus_one, 0);
        game.prepare_triggers();
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(trigger.controller, player);
        assert_eq!(trigger.source().unwrap().object, original);
        assert!(trigger.targets.is_empty());
        let mut indexed = game.clone();
        for _ in 0..2 {
            let actor = indexed.actor().unwrap();
            let index = indexed
                .legal_actions()
                .iter()
                .position(|action| *action == Action::Pass)
                .unwrap();
            indexed
                .apply_index(actor, indexed.revision(), index)
                .unwrap();
        }
        let mut reentered = game.clone();
        reentered.move_object(friend, Zone::Exile);
        reentered.move_object(friend, Zone::Battlefield);
        settle(&mut reentered);
        assert_eq!(reentered.object_view(friend).counters.plus_one, 0);
        pass_pair(&mut game);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(friend).counters.plus_one, 2);
        assert_eq!(game.object_view(enemy).counters.plus_one, 0);
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.object_view(friend).zone, Zone::Exile);
        assert_eq!(indexed.object_view(source).controller, player);
    }
}

#[test]
fn abandoning_the_link_before_return_or_suppressing_the_entry_skips_the_trigger() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE_AND_WATCH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let token = spawn(
        &mut game,
        player.other(),
        Card::DrakeToken,
        Zone::Battlefield,
    );
    let source = enter_source(&mut game, player);
    act(&mut game, target(friend));
    act(&mut game, target(token));
    let mut same_controller = game.clone();
    same_controller.change_controller(same_controller.object_ref(token), player);
    pass_pair(&mut same_controller);
    assert_eq!(same_controller.object_view(friend).zone, Zone::Battlefield);
    assert_eq!(same_controller.object_view(token).zone, Zone::Battlefield);
    let mut source_gone = game.clone();
    source_gone.move_object(source, Zone::Graveyard);
    pass_pair(&mut source_gone);
    assert_eq!(source_gone.object_view(friend).zone, Zone::Battlefield);
    assert_eq!(source_gone.object_view(token).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(friend).zone, Zone::Exile);

    let mut early_return = game.clone();
    early_return.move_object(friend, Zone::Battlefield);
    early_return.move_object(source, Zone::Graveyard);
    early_return.prepare_triggers();
    assert!(early_return.state.stack.is_empty());
    assert_eq!(early_return.object_view(friend).counters.plus_one, 0);

    put(&mut game, player.other(), "Torpor Orb", Zone::Battlefield);
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    assert_eq!(game.object_view(friend).zone, Zone::Battlefield);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(friend).counters.plus_one, 0);
    assert_eq!(game.object_view(token).zone, Zone::Outside);
}

#[test]
fn two_cards_returning_under_the_same_owner_queue_separate_delayed_triggers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE_AND_WATCH)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), player.other());
    let source = enter_source(&mut game, player);
    finish_exile(&mut game, &[own, stolen]);
    game.move_object(source, Zone::Graveyard);
    for card in [own, stolen] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert_eq!(game.object_view(card).counters.plus_one, 0);
    }
    game.prepare_triggers();
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    assert_eq!(
        game.object_view(own).counters.plus_one + game.object_view(stolen).counters.plus_one,
        2
    );
    pass_pair(&mut game);
    for card in [own, stolen] {
        assert_eq!(game.object_view(card).counters.plus_one, 2);
    }
}
