//! Exact batch entry observers use actual cast receipts and entry characteristics.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreaturesEnterYouWithoutManaSpent,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn entry_observer_distinguishes_paid_free_and_paid_additional_casts() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let paid_observer = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, paid_observer, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    let paid_other = put(&mut game, player, "Savannah Lions", Zone::Hand);
    cast(&mut game, paid_other, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    put(&mut game, player, "Omniscience", Zone::Battlefield);
    for (kicked, expected_draws) in [(true, 0), (false, 1)] {
        let entrant = put(&mut game, player, "Gnarlid Colony", Zone::Hand);
        act(
            &mut game,
            Action::AnnounceFree {
                card: entrant,
                face: CastFace::Normal,
                flash_surcharge: false,
            },
        );
        act(&mut game, Action::ChooseKicker { pay: kicked });
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(
            game.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Free
        );
        assert_eq!(
            game.state.stack.last().unwrap().cast.unwrap().payment != [0; 6],
            kicked
        );
        settle(&mut game);
        assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            expected_draws
        );
    }
}

fn order_entries(game: &mut Game) {
    for _ in 0..4 {
        let Some(action) = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::ChooseEntryTimestamp { .. }))
        else {
            assert!(game.state.entry_batch.is_none());
            game.prepare_triggers();
            return;
        };
        act(game, action);
    }
    panic!("entry timestamp choice budget exhausted");
}

#[test]
fn a_batch_including_the_uncast_observer_triggers_only_once_and_ignores_other_tokens() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let other = put(&mut game, player, "Savannah Lions", Zone::Graveyard);
    let moves = [observer, other]
        .into_iter()
        .map(|card| game.entry_move(card, Zone::Battlefield, false))
        .collect();
    game.stage_entries(moves, None);
    order_entries(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().id, observer);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    game.create_tokens(player, Card::from_catalogue_id(5323), 2, false);
    order_entries(&mut game);
    assert!(game.state.stack.is_empty() && game.state.resolving.is_none());
    assert_eq!(
        game.state
            .objects
            .iter()
            .filter(|object| { object.zone == Zone::Battlefield && object.is_token() })
            .count(),
        2,
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn a_paid_cast_receipt_disqualifies_the_otherwise_eligible_whole_batch() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let mut parent = scenario(player);
    put(&mut parent, player, "Grizzly Bears", Zone::Battlefield);
    let uncast = put(&mut parent, player, "Llanowar Elves", Zone::Graveyard);
    let casted = put(&mut parent, player, "Savannah Lions", Zone::Hand);
    cast(&mut parent, casted, None);
    let spell = parent.state.stack.pop().unwrap();
    let cast_event = spell.actual_cast_event().unwrap();
    assert_ne!(cast_event.payment, [0; 6]);
    for (has_payment, draws) in [(false, 1), (true, 0)] {
        let mut game = parent.clone();
        let first = game.entry_move(uncast, Zone::Battlefield, false);
        let mut second = game.entry_move(casted, Zone::Battlefield, false);
        // Exercise the common batch dispatcher with both kinds of actual
        // receipts in a simultaneous event assembled by the fixture.
        second.cast_origin = Some(Zone::Hand);
        second.cast_event = Some(Box::new(CastPaymentEvent {
            payment: if has_payment {
                cast_event.payment
            } else {
                [0; 6]
            },
            ..cast_event
        }));
        second.cast_payment = second.cast_event.as_ref().map(|event| event.payment);
        game.stage_entries(vec![first, second], None);
        order_entries(&mut game);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            draws
        );
    }
}

#[test]
fn convoke_receipts_drive_entry_counters_and_keep_exact_trigger_recipients() {
    use rustmage_core::cards::authored::CardExtras;
    use rustmage_core::engine::convoke::ConvokeContribution;
    const RECEIVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            has_convoke: true,
            entry_counter_rules: &[EntryCounterRule {
                guard: StepGuard::Always,
                amount: EntryCounterAmount::PerConvokingCreature(2),
            }],
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ConvokingCreatures),
                Instruction::PutCountersOnConvokers(CounterKind::Flying),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RECEIVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let survivor = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let returning = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let remaining = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::BeginConvoke);
    for (card, contribution) in [
        (survivor, ConvokeContribution::Generic),
        (returning, ConvokeContribution::Green),
    ] {
        let object = game.object_ref(card);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution,
            },
        );
    }
    let before_pay = game.snapshot();
    pay(&mut game);
    assert_eq!(
        game.state
            .stack
            .last()
            .unwrap()
            .convokers()
            .unwrap()
            .as_slice(),
        [game.object_ref(survivor), game.object_ref(returning)]
    );
    let after_pay = game.snapshot();
    game.restore(&before_pay).unwrap();
    pay(&mut game);
    assert_eq!(game.snapshot(), after_pay);
    let before_departure = game.object_ref(returning);
    game.move_object(returning, Zone::Graveyard);
    game.move_object(returning, Zone::Battlefield);
    assert_ne!(before_departure, game.object_ref(returning));
    settle(&mut game);
    assert_eq!(game.counter_count(spell, CounterKind::PlusOne), 4);
    assert_eq!(game.state.players[p.index()].life, 22);
    assert_eq!(game.counter_count(survivor, CounterKind::Flying), 1);
    assert_eq!(game.counter_count(returning, CounterKind::Flying), 0);
    assert_eq!(game.counter_count(remaining, CounterKind::Flying), 0);

    game.move_object(spell, Zone::Graveyard);
    game.move_object(spell, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(spell, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[p.index()].life, 22);
}

#[test]
fn convoke_receipt_bounds_private_library_selection_after_departure() {
    use rustmage_core::cards::authored::CardExtras;
    use rustmage_core::engine::convoke::ConvokeContribution;

    const RECEIVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            has_convoke: true,
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 6,
                    count: LibrarySelectionCount::Fixed(2),
                    filter: LibrarySelectionFilter::Kinds(1),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::Shuffle,
                },
                look: LibraryLook::Fixed(6),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: Some(AmountValue::ConvokingCreatures),
            })],
        }],
        ..CardRules::EMPTY
    };

    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RECEIVER)]);
    for (player, convoke) in [(Player::P0, true), (Player::P1, false)] {
        let mut game = scenario(player);
        let outsider = put(&mut game, player, "Savannah Lions", Zone::Library);
        let high_front = put(
            &mut game,
            player,
            "Ojer Taq, Deepest Foundation",
            Zone::Library,
        );
        let one = put(&mut game, player, "Savannah Lions", Zone::Library);
        let two = put(&mut game, player, "Bear Cub", Zone::Library);
        let spare = put(&mut game, player, "Llanowar Elves", Zone::Library);
        let other_kind = put(&mut game, player, "Shock", Zone::Library);
        put(&mut game, player, "Forest", Zone::Library);
        let generic = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let green = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        let entrant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        if convoke {
            act(&mut game, Action::AnnounceCast { card: entrant });
            act(&mut game, Action::BeginConvoke);
            for (card, contribution) in [
                (generic, ConvokeContribution::Generic),
                (green, ConvokeContribution::Green),
            ] {
                let object = game.object_ref(card);
                act(
                    &mut game,
                    Action::ChooseConvoker {
                        object,
                        contribution,
                    },
                );
            }
            pay(&mut game);
        } else {
            cast(&mut game, entrant, None);
        }

        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
        if convoke {
            // Neither tapped witness has to remain on the battlefield. The
            // spell's receipt already belongs to the pending entry trigger.
            game.move_object(green, Zone::Graveyard);
            game.move_object(generic, Zone::Exile);
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let own = game.observe(player).library_selection.unwrap();
        assert_eq!(own.remaining.len(), 6);
        let opponent = player.other();
        assert!(game.observe(opponent).library_selection.is_none());
        assert!(game.observe(opponent).actions.is_empty());
        for card in [outsider, high_front, other_kind] {
            reject(&mut game, Action::SelectLibrary { card });
        }

        let rng = game.state.rng;
        let mut decline = game.clone();
        act(&mut decline, Action::FinishLibrarySelection);
        settle(&mut decline);
        assert_ne!(decline.state.rng, rng);
        assert_eq!(decline.object_view(one).zone, Zone::Library);
        assert_eq!(decline.object_view(two).zone, Zone::Library);
        if !convoke {
            assert!(own.candidates.is_empty());
            continue;
        }

        assert_eq!(
            own.candidates,
            [spare, two, one].map(|id| game.object_ref(id))
        );
        act(&mut game, Action::SelectLibrary { card: one });
        act(&mut game, Action::SelectLibrary { card: two });
        reject(&mut game, Action::SelectLibrary { card: spare });
        let saved = game.snapshot();
        let revision = game.revision();
        let finish = Action::FinishLibrarySelection;
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &finish)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, finish.clone());
        settle(&mut game);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let public = game.observe(opponent);
        for card in [one, two] {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
            assert!(public.known_hand.contains(&game.object_ref(card)));
        }
        for card in [outsider, high_front, other_kind, spare] {
            assert_eq!(game.object_view(card).zone, Zone::Library);
        }
        assert_ne!(game.state.rng, rng);
        indexed.restore(&saved).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut indexed, finish);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}
