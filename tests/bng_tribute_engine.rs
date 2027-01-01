//! The as-entry choice belongs to the opponent, even during resolution.
use crate::support::*;
use Player::{P0, P1};
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

use crate::forks;

const BEAR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        tribute: Some(1),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersTributeUnpaid,
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn tribute_is_a_single_opponent_decision_without_priority_or_targeting() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BEAR)]);
    let mut g = scenario(P0);
    put(&mut g, P1, "Leyline of Sanctity", Zone::Battlefield);
    let id = put(&mut g, P0, "Grizzly Bears", Zone::Hand);
    cast(&mut g, id, None);
    assert!(g.observe(P1).entry_tribute.is_none());
    resolve(&mut g);
    assert_eq!(g.actor(), Some(P1));
    assert_eq!(g.object_view(id).zone, Zone::Stack);
    let entrant = g.object_ref(id);
    for seat in [P0, P1] {
        let choice = g.observe(seat).entry_tribute.unwrap();
        assert_eq!(choice.entrant, Some(entrant));
        assert_eq!(choice.counters, 1);
    }
    let pay = Action::ChooseEntryTribute { pay: true };
    let decline = Action::ChooseEntryTribute { pay: false };
    assert_eq!(
        g.legal_actions(),
        vec![Action::Concede, pay.clone(), decline.clone()]
    );
    let before = g.snapshot();
    assert!(g.apply(P0, pay.clone()).is_err());
    assert_eq!(before, g.snapshot());
    reject(&mut g, Action::Pass);
    let mut paid = g.clone();
    forks::branch(&mut paid, pay);
    assert_eq!(paid.counter_count(id, CounterKind::PlusOne), 1);
    assert!(paid.state.stack.is_empty());
    assert!(paid.put_counter_on_source_this_turn(paid.object_ref(id), P1));
    assert!(!paid.put_counter_on_source_this_turn(paid.object_ref(id), P0));
    forks::branch(&mut g, decline);
    assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
    assert_eq!(g.state.stack.len(), 1);
    let life = g.state.players[0].life;
    resolve(&mut g);
    assert_eq!(g.state.players[0].life, life + 3);
}

#[test]
fn opponent_places_tribute_separately_and_payment_survives_rounding_to_zero() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BEAR)]);
    for (vorinclex, extra, own, other) in
        [(P0, 0, 0, 0), (P0, 1, 2, 0), (P1, 1, 0, 2), (P1, 2, 1, 2)]
    {
        let mut g = scenario(P0);
        put(
            &mut g,
            vorinclex,
            "Vorinclex, Monstrous Raider",
            Zone::Battlefield,
        );
        let id = put(&mut g, P0, "Grizzly Bears", Zone::Graveyard);
        let mut movement = g.entry_move(id, Zone::Battlefield, false);
        movement.effect_counter = Some((CounterKind::PlusOne, extra));
        g.stage_entries(vec![movement], None);
        assert!(g.advance_entries());
        forks::branch(&mut g, Action::ChooseEntryTribute { pay: true });
        if extra != 0 {
            // The two Vorinclex abilities apply to disjoint portions of one
            // event. Their controller can put either replacement first.
            let choices: Vec<_> = g
                .legal_actions()
                .into_iter()
                .filter(|a| matches!(a, Action::ChooseReplacement { .. }))
                .collect();
            assert_eq!(choices.len(), 2);
            for answer in &choices {
                let mut trial = g.clone();
                forks::branch(&mut trial, answer.clone());
                assert_eq!(trial.counter_count(id, CounterKind::PlusOne), own + other);
            }
            act(&mut g, choices[0].clone());
        }
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), own + other);
        assert!(g.state.stack.is_empty());
        assert!(g.state.pending_triggers.is_empty());
        assert_eq!(
            g.put_counter_on_source_this_turn(g.object_ref(id), P0),
            own > 0
        );
        assert_eq!(
            g.put_counter_on_source_this_turn(g.object_ref(id), P1),
            other > 0
        );
    }
}

#[test]
fn scales_changes_one_entry_even_when_both_players_place_plus_one_counters() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BEAR)]);
    let mut g = scenario(P0);
    put(&mut g, P0, "Hardened Scales", Zone::Battlefield);
    let id = put(&mut g, P0, "Grizzly Bears", Zone::Graveyard);
    let mut movement = g.entry_move(id, Zone::Battlefield, false);
    movement.effect_counter = Some((CounterKind::PlusOne, 1));
    g.stage_entries(vec![movement], None);
    assert!(g.advance_entries());
    forks::branch(&mut g, Action::ChooseEntryTribute { pay: true });
    assert_eq!(g.counter_count(id, CounterKind::PlusOne), 3);
    for player in [P0, P1] {
        assert!(g.put_counter_on_source_this_turn(g.object_ref(id), player));
    }
}

#[test]
fn copying_a_tribute_card_offers_payment_after_copy_unless_prohibited() {
    const COPY: CardRules = CardRules {
        effect: Effect::Creature(0, 0),
        extras: &CardExtras {
            entry_copy: Some(EntryCopySpec {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                optional: true,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const STOP: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CounterProhibition(1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BEAR),
        (Card::from_name("Hill Giant").unwrap(), &COPY),
        (Card::from_name("Short Bow").unwrap(), &STOP),
    ]);
    for prohibited in [true, false] {
        let mut g = scenario(P0);
        let source = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
        if prohibited {
            put(&mut g, P1, "Short Bow", Zone::Battlefield);
        } else {
            put(&mut g, P0, "Hardened Scales", Zone::Battlefield);
        }
        let id = put(&mut g, P0, "Hill Giant", Zone::Hand);
        cast(&mut g, id, None);
        resolve(&mut g);
        assert!(g.observe(P1).entry_tribute.is_none());
        let object = Some(g.object_ref(source));
        act(&mut g, Action::ChooseEntryCopy { object });
        if !prohibited {
            assert_eq!(
                g.observe(P1).entry_tribute.unwrap().card,
                Card::GrizzlyBears
            );
            assert_eq!(g.actor(), Some(P1));
            forks::branch(&mut g, Action::ChooseEntryTribute { pay: true });
        }
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert_eq!(g.object_view(id).card, Card::GrizzlyBears);
        assert_eq!(
            g.counter_count(id, CounterKind::PlusOne),
            if prohibited { 0 } else { 2 }
        );
        assert_eq!(g.state.stack.len(), usize::from(prohibited));
    }
}

#[test]
fn simultaneous_entrants_keep_independent_answers_and_hidden_zone_references() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BEAR)]);
    let mut g = scenario(P0);
    let first = put(&mut g, P0, "Grizzly Bears", Zone::Hand);
    let second = put(&mut g, P1, "Grizzly Bears", Zone::Graveyard);
    let mut a = g.entry_move(first, Zone::Battlefield, false);
    a.effect_counter = Some((CounterKind::PlusOne, 2));
    let b = g.entry_move(second, Zone::Battlefield, false);
    g.stage_entries(vec![b, a], None);
    assert!(g.advance_entries());
    assert_eq!(g.actor(), Some(P1));
    assert_eq!(g.observe(P1).entry_tribute.unwrap().entrant, None);
    assert_eq!(
        g.observe(P1).entry_tribute.unwrap().card,
        Card::GrizzlyBears
    );
    assert_eq!(
        g.observe(P0).entry_tribute.unwrap().entrant,
        Some(g.object_ref(first))
    );
    let mut paid = g.clone();
    forks::branch(&mut paid, Action::ChooseEntryTribute { pay: true });
    forks::branch(&mut g, Action::ChooseEntryTribute { pay: false });
    for (trial, answer) in [(&paid, true), (&g, false)] {
        for viewer in [P0, P1] {
            let observation = trial.observe(viewer);
            let [row] = observation.entry_tribute_answers.as_slice() else {
                panic!("expected only the first entrant's answer");
            };
            assert_eq!(row.card, Card::GrizzlyBears);
            assert_eq!(row.entrant, (viewer == P0).then_some(g.object_ref(first)));
            assert_eq!(row.paid, Some(answer));
            assert_eq!(row.pending_plus_one, 2 + u64::from(answer));
            assert!(!row.riot_haste);
        }
    }
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.actor(), Some(P0));
    assert_eq!(
        g.observe(P0).entry_tribute.unwrap().entrant,
        Some(g.object_ref(second))
    );
    forks::branch(&mut g, Action::ChooseEntryTribute { pay: true });
    assert_eq!(g.counter_count(first, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(second, CounterKind::PlusOne), 1);
    assert!(g.observe(P0).entry_tribute_answers.is_empty());
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn each_entry_chooser_observes_the_other_players_prior_answer() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BEAR)]);
    let mut g = scenario(P0);
    put(&mut g, P0, "Rhythm of the Wild", Zone::Battlefield);
    let id = put(&mut g, P0, "Grizzly Bears", Zone::Hand);
    cast(&mut g, id, None);
    resolve(&mut g);
    for tribute_first in [false, true] {
        let mut ordered = g.clone();
        act(
            &mut ordered,
            Action::ChooseEntryTributeOrder { tribute_first },
        );
        let answers = [false, true].map(|yes| {
            let mut trial = ordered.clone();
            let answer = if tribute_first {
                Action::ChooseEntryTribute { pay: yes }
            } else {
                Action::ChooseEntryRiot { counter: yes }
            };
            forks::branch(&mut trial, answer);
            let actor = if tribute_first { P0 } else { P1 };
            assert_eq!(trial.actor(), Some(actor));
            let view = trial.observe(actor).entry_tribute.unwrap();
            assert_eq!(view.paid, tribute_first.then_some(yes));
            assert_eq!(view.pending_plus_one, u64::from(yes));
            assert_eq!(view.riot_haste, !tribute_first && !yes);
            view
        });
        assert_ne!(answers[0], answers[1], "tribute first: {tribute_first}");
    }
}

#[test]
fn the_entrant_controller_orders_each_riot_relative_to_tribute() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BEAR)]);
    let mut g = scenario(P0);
    for _ in 0..2 {
        put(&mut g, P0, "Rhythm of the Wild", Zone::Battlefield);
    }
    let id = put(&mut g, P0, "Grizzly Bears", Zone::Hand);
    cast(&mut g, id, None);
    resolve(&mut g);
    assert_eq!(
        g.actor(),
        Some(P0),
        "the controller orders the replacements"
    );

    assert_eq!(g.observe(P0).entry_riot.unwrap().remaining, 2);
    reject(&mut g, Action::ChooseEntryTribute { pay: false });
    for before in 0..=2 {
        let mut trial = g.clone();
        for i in 0..before {
            assert_eq!(trial.observe(P0).entry_riot.unwrap().remaining, 2 - i);
            forks::branch(
                &mut trial,
                Action::ChooseEntryTributeOrder {
                    tribute_first: false,
                },
            );
            forks::branch(&mut trial, Action::ChooseEntryRiot { counter: true });
        }
        if before < 2 {
            forks::branch(
                &mut trial,
                Action::ChooseEntryTributeOrder {
                    tribute_first: true,
                },
            );
        }
        assert_eq!(trial.actor(), Some(P1));
        forks::branch(&mut trial, Action::ChooseEntryTribute { pay: true });
        for _ in before..2 {
            forks::branch(&mut trial, Action::ChooseEntryRiot { counter: false });
        }
        assert_eq!(
            trial.counter_count(id, CounterKind::PlusOne),
            before as u64 + 1
        );
        assert_eq!(trial.keywords(id).contains(Keywords::HASTE), before < 2);
        assert!(trial.state.stack.is_empty());
    }
}
