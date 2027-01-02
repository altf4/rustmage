//! Exact source identity and one shuffle per affected library.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const RETURN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLACK),
        &[
            Instruction::gain_life(5),
            Instruction::ShuffleSourceAndControllerGraveyard,
        ],
    )],
    ..CardRules::EMPTY
};

fn activate(g: &mut Game, card: CardId) {
    branch(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
    assert_eq!(g.object_view(card).zone, Zone::Battlefield);
}

fn resolve(g: &mut Game, shuffle: &[Player]) {
    let mut rng = g.state.rng;
    act(g, Action::Pass);
    branch(g, Action::Pass);
    for &p in shuffle {
        // Each library's final count determines exactly how many random draws it needs.
        let mut cards = g.state.players[p.index()].library.to_vec();
        rng.shuffle(&mut cards);
    }
    assert_eq!(g.state.rng, rng);
}

#[test]
fn combined_shuffle_tracks_ownership_and_exact_battlefield_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN)]);
    for controller in [P, Q] {
        for owner in [P, Q] {
            let mut original = scenario(controller);
            let source = spawn(&mut original, owner, Card::GrizzlyBears, Zone::Battlefield);
            if owner != controller {
                original.change_controller(original.object_ref(source), controller);
            }
            let own = put(
                &mut original,
                controller,
                "Lightning Strike",
                Zone::Graveyard,
            );
            let foreign = put(&mut original, controller.other(), "Plains", Zone::Graveyard);
            let held = put(&mut original, controller, "Swamp", Zone::Hand);
            activate(&mut original, source);
            for dest in [
                None,
                Some(Zone::Graveyard),
                Some(Zone::Exile),
                Some(Zone::Battlefield),
            ] {
                let mut g = original.clone();
                if let Some(zone) = dest {
                    if zone == Zone::Battlefield {
                        g.move_object(source, Zone::Exile);
                    }
                    g.move_object(source, zone);
                }
                let both = owner != controller && dest.is_none();
                let shuffles = if both {
                    &[P, Q][..]
                } else {
                    std::slice::from_ref(&controller)
                };
                let untouched = g.state.players[controller.other().index()].library.clone();
                resolve(&mut g, shuffles);
                assert_eq!(g.state.players[controller.index()].life, 25);
                assert_eq!(g.state.players[controller.other().index()].life, 20);
                assert_eq!(g.object_view(held).zone, Zone::Hand);
                assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
                assert!(g.state.players[controller.index()].library.contains(&own));
                let expected = match dest {
                    None => Zone::Library,
                    Some(Zone::Graveyard) if controller == owner => Zone::Library,
                    Some(zone) => zone,
                };
                assert_eq!(g.object_view(source).zone, expected);
                assert_eq!(
                    g.state.players[owner.index()].library.contains(&source),
                    expected == Zone::Library
                );
                if !both {
                    assert_eq!(
                        g.state.players[controller.other().index()].library,
                        untouched
                    );
                }
            }
        }
    }
}

#[test]
fn a_second_activation_shuffles_even_after_the_first_one_empties_the_graveyard() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, Card::GrizzlyBears, Zone::Battlefield);
    let card = put(&mut g, P, "Shock", Zone::Graveyard);
    activate(&mut g, source);
    activate(&mut g, source);
    resolve(&mut g, &[P]);
    assert_eq!(g.object_view(source).zone, Zone::Library);
    assert_eq!(g.object_view(card).zone, Zone::Library);
    assert_eq!(g.state.players[0].life, 25);
    let first = g.object_ref(source);
    resolve(&mut g, &[P]);
    assert_eq!(g.object_ref(source), first);
    assert_eq!(g.state.players[0].life, 30);
    assert_eq!(g.state.players[0].library.len(), 10);
}
