//! Revealed cards that stay on top and additions that survive their marker.
use crate::support::*;
use Player::{P0, P1};
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

use crate::forks;

const DEPLOY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RevealTopIfDeployable {
                kinds: ARTIFACT_KIND | CREATURE_KIND | LAND_KIND,
                skip: 2,
            },
            Instruction::may(1),
            Instruction::DeployRevealedTopWithCharacteristics {
                counter: CounterKind::Manifestation,
                addition: CharacteristicAddition {
                    card_types: ENCHANTMENT_KIND,
                    creature_types: &[],
                    colors: 0,
                    duration: AnimationDuration::Permanent,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};

fn reveal(g: &mut Game) {
    let spell = put(g, P0, "Opt", Zone::Hand);
    cast(g, spell, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn public_reveal_keeps_the_top_card_if_ineligible_declined_or_caged() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DEPLOY)]);
    for (name, cage, offer) in [
        ("Shock", false, false),
        ("Grizzly Bears", true, false),
        ("Forest", true, true),
        ("Short Bow", false, true),
    ] {
        let mut g = scenario(P0);
        if cage {
            put(&mut g, P1, "Grafdigger's Cage", Zone::Battlefield);
        }
        let top = put(&mut g, P0, name, Zone::Library);
        let next = g.state.players[0].library.len();
        reveal(&mut g);
        let accept = Action::ChooseOptional { accept: true };
        assert_eq!(g.legal_actions().contains(&accept), offer, "{name}");
        if offer {
            forks::branch(&mut g, Action::ChooseOptional { accept: false });
        }
        assert_eq!(g.state.players[0].library.len(), next);
        assert_eq!(g.object_view(top).zone, Zone::Library);
        for seat in [P0, P1] {
            assert_eq!(
                g.observe(seat).known_library_top[0].unwrap().card.name(),
                name
            );
        }
    }
    let mut empty = scenario(P0);
    while let Some(&id) = empty.state.players[0].library.last() {
        empty.move_object(id, Zone::Graveyard);
    }
    reveal(&mut empty);
    assert!(empty.state.stack.is_empty());
    assert!(empty.observe(P1).known_library_top[0].is_none());
}

#[test]
fn enchantment_addition_precedes_constellation_and_outlives_the_manifestation_counter() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DEPLOY)]);
    for (name, base) in [
        ("Forest", LAND_KIND),
        ("Grizzly Bears", CREATURE_KIND),
        ("Short Bow", ARTIFACT_KIND),
    ] {
        let mut g = scenario(P0);
        put(&mut g, P0, "Eidolon of Blossoms", Zone::Battlefield);
        put(&mut g, P0, "Doubling Season", Zone::Battlefield);
        let top = put(&mut g, P0, name, Zone::Library);
        reveal(&mut g);
        forks::branch(&mut g, Action::ChooseOptional { accept: true });
        assert_eq!(g.object_view(top).zone, Zone::Battlefield);
        assert!(!g.object_view(top).entered_from_cast_spell);
        assert_ne!(g.object_view(top).kinds & base, 0);
        assert_ne!(g.object_view(top).kinds & ENCHANTMENT_KIND, 0);
        assert_eq!(g.counter_count(top, CounterKind::Manifestation), 2);
        assert_eq!(
            g.state.stack.len(),
            1,
            "constellation sees the entering {name}"
        );
        assert!(g.observe(P1).known_library_top[0].is_none());
        g.set_counters(top, Counters::default());
        assert_ne!(g.object_view(top).kinds & ENCHANTMENT_KIND, 0);
        g.move_object(top, Zone::Exile);
        g.move_object(top, Zone::Battlefield);
        assert_eq!(g.object_view(top).kinds & ENCHANTMENT_KIND, 0);
    }
}

const OFFER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &rustmage_core::cards::authored::CardExtras {
        tribute: Some(1),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn entry_counter_replacement_does_not_identify_the_revealed_library_slot() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &DEPLOY),
        (Card::GrizzlyBears, &OFFER),
    ]);
    let mut g = scenario(P0);
    put(&mut g, P0, "Vorinclex, Monstrous Raider", Zone::Battlefield);
    let id = put(&mut g, P0, "Grizzly Bears", Zone::Library);
    reveal(&mut g);
    forks::branch(&mut g, Action::ChooseOptional { accept: true });
    forks::branch(&mut g, Action::ChooseEntryTribute { pay: true });
    assert!(g.observe(P0).replacement_choice.is_some());
    assert!(g.observe(P1).replacement_choice.is_none());
    let opponent = g.observe(P1);
    let [answer] = opponent.entry_tribute_answers.as_slice() else {
        panic!("the public answer must persist during a replacement");
    };
    assert_eq!(answer.entrant, None);
    assert_eq!(answer.paid, Some(true));
    assert_eq!(answer.card, Card::GrizzlyBears);
    let answer = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ChooseReplacement { .. }))
        .unwrap();
    forks::branch(&mut g, answer);
    assert_eq!(g.counter_count(id, CounterKind::Manifestation), 2);
    assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
}

#[test]
fn a_revealed_tribute_face_does_not_disclose_a_private_library_slot() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &DEPLOY),
        (Card::GrizzlyBears, &OFFER),
    ]);
    for riot in [false, true] {
        let mut g = scenario(P0);
        if riot {
            put(&mut g, P0, "Rhythm of the Wild", Zone::Battlefield);
        }
        let id = put(&mut g, P0, "Grizzly Bears", Zone::Library);
        reveal(&mut g);
        forks::branch(&mut g, Action::ChooseOptional { accept: true });
        let opponent = g.observe(P1);
        let top = opponent.known_library_top[0].unwrap();
        assert_eq!(top.card, Card::GrizzlyBears);
        assert_ne!(top.object, g.object_ref(id));
        assert_eq!(opponent.entry_tribute.unwrap().entrant, None);
        if riot {
            assert!(
                opponent.entry_riot.is_none(),
                "the order prompt must redact the slot"
            );
            forks::branch(
                &mut g,
                Action::ChooseEntryTributeOrder {
                    tribute_first: false,
                },
            );
            assert!(
                g.observe(P1).entry_riot.is_none(),
                "the Riot prompt must redact the slot"
            );
            forks::branch(&mut g, Action::ChooseEntryRiot { counter: false });
            assert_eq!(g.observe(P1).entry_tribute.unwrap().entrant, None);
        }
        forks::branch(&mut g, Action::ChooseEntryTribute { pay: true });
        assert_eq!(g.counter_count(id, CounterKind::Manifestation), 1);
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
}
