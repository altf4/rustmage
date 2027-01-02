use crate::{
    activation,
    flows::choose_targets,
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn glimpse_privately_takes_one_of_three_and_sends_only_the_rest_to_the_graveyard() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Glimpse the Future", Hand);
    let [below, a, b, c] =
        ["Lightning Strike", "Shock", "Bear Cub", "Island"].map(|n| put(&mut g, P, n, Library));
    cast(&mut g, spell, None);
    passes(&mut g);
    let view = g.observe(P).library_selection.unwrap();
    assert_eq!(
        view.remaining.iter().map(|o| o.id).collect::<Vec<_>>(),
        [c, b, a]
    );
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::FinishLibrarySelection);
    reject(&mut g, Action::SelectLibrary { card: below });
    for card in [a, b, c] {
        let mut child = g.clone();
        branch(&mut child, Action::SelectLibrary { card });
        branch(&mut child, Action::FinishLibrarySelection);
        settle(&mut child);
        for id in [a, b, c] {
            assert_eq!(
                child.object_view(id).zone,
                if id == card { Hand } else { Graveyard }
            );
        }
        assert_eq!(child.top_library_card(P), Some(below));
        assert!(
            !child
                .observe(Q)
                .known_hand
                .contains(&child.object_ref(card))
        );
        assert_eq!(child.state.players[0].cards_drawn_this_turn, 0);
    }
}

fn jace(g: &mut Game) -> CardId {
    let id = put(g, P, "Jace, Memory Adept", Hand);
    cast(g, id, None);
    settle(g);
    assert_eq!(g.counter_count(id, CounterKind::Loyalty), 4);
    reject(g, activation(id, 2));
    id
}

#[test]
fn jace_draws_before_self_mill_and_can_mill_ten_of_either_library() {
    for p in [P, Q] {
        let mut g = scenario(P);
        let walker = jace(&mut g);
        let next = put(&mut g, p, "Divination", Library);
        let draw = put(&mut g, P, "Hill Giant", Library);
        branch(&mut g, activation(walker, 0));
        aim(&mut g, Target::Player(p));
        pay_if_pending(&mut g);
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
        settle(&mut g);
        assert_eq!(g.object_view(draw).zone, Hand);
        assert_eq!(g.object_view(next).zone, Graveyard);
        reject(&mut g, activation(walker, 1));

        let mut zero = scenario(P);
        let walker = jace(&mut zero);
        for _ in 0..5 {
            put(&mut zero, p, "Island", Library);
        }
        branch(&mut zero, activation(walker, 1));
        aim(&mut zero, Target::Player(p));
        pay_if_pending(&mut zero);
        settle(&mut zero);
        assert_eq!(zero.counter_count(walker, CounterKind::Loyalty), 4);
        assert_eq!(zero.library_card_count(p), 3);
        assert_eq!(zero.library_card_count(p.other()), 8);
        assert_eq!(zero.state.players[0].cards_drawn_this_turn, 0);
    }
}

#[test]
fn jace_can_choose_neither_either_or_both_and_simultaneous_empty_draws_tie() {
    let mut g = scenario(P);
    let walker = jace(&mut g);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    branch(&mut g, activation(walker, 2));
    let both = [Target::Player(P), Target::Player(Q)];
    for targets in [&both[..0], &both[..1], &both[1..], &both[..]] {
        let mut child = g.clone();
        for p in [P, Q] {
            for _ in 0..14 {
                put(&mut child, p, "Island", Library);
            }
        }
        choose_targets(&mut child, targets);
        pay_if_pending(&mut child);
        assert_eq!(child.object_view(walker).zone, Graveyard);
        settle(&mut child);
        assert!(child.outcome().is_none());
        for p in [P, Q] {
            let amount = if targets.contains(&Target::Player(p)) {
                20
            } else {
                0
            };
            assert_eq!(child.library_card_count(p), 22 - amount);
        }
    }
    choose_targets(&mut g, &both);
    pay_if_pending(&mut g);
    settle(&mut g);
    assert_eq!(g.outcome(), Some(Outcome::Draw));
}

#[test]
fn mindseeker_casts_only_one_of_the_five_milled_cards_and_only_during_resolution() {
    for zone in [Graveyard, Exile] {
        let mut g = scenario(P);
        if zone == Exile {
            put(&mut g, Q, "Rest in Peace", Battlefield);
        }
        let old = put(&mut g, Q, "Shock", zone);
        let [below, land, body, instant, spell, third] = [
            "Cancel",
            "Island",
            "Hill Giant",
            "Shock",
            "Divination",
            "Forest",
        ]
        .map(|name| put(&mut g, Q, name, Library));
        let fish = put(&mut g, P, "Jace's Mindseeker", Hand);
        cast(&mut g, fish, None);
        passes(&mut g);
        assert_eq!(stats(&g, fish), (4, 4));
        assert!(g.keywords(fish).contains(Keywords::FLYING));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        aim(&mut g, Target::Player(Q));
        g.state.players[0].mana = [0; 6];
        passes(&mut g);
        assert_eq!(g.top_library_card(Q), Some(below));
        for id in [land, body, instant, spell, third] {
            assert_eq!(g.object_view(id).zone, zone);
        }
        let now = |object| Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        };
        for id in [old, body, land, below] {
            let action = now(g.object_ref(id));
            reject(&mut g, action);
        }
        let mut skip = g.clone();
        branch(&mut skip, Action::FinishResolutionCasts);
        let late = now(skip.object_ref(spell));
        reject(&mut skip, late);
        for id in [instant, spell] {
            let mut child = g.clone();
            branch(&mut child, now(g.object_ref(id)));
            if id == instant {
                aim(&mut child, Target::Player(Q));
            }
            pay_if_pending(&mut child);
            let item = child.state.stack.last().unwrap();
            let cast = item.cast.unwrap();
            assert_eq!(
                (item.controller, cast.origin, cast.method, cast.payment),
                (P, zone, CastMethod::Free, [0; 6])
            );
            let other = if id == spell { instant } else { spell };
            reject(&mut child, now(g.object_ref(other)));
            branch(&mut child, Action::FinishResolutionCasts);
            settle(&mut child);
            assert_eq!(
                child.state.players[0].cards_drawn_this_turn,
                if id == spell { 2 } else { 0 }
            );
            assert_eq!(
                child.state.players[1].life,
                if id == instant { 18 } else { 20 }
            );
            assert_eq!(child.object_view(id).zone, zone);
            assert_eq!(child.object_view(id).owner, Q);
        }
    }
}

#[test]
fn traumatize_rounds_down_after_an_opportunity_changes_the_library_size() {
    for p in [P, Q] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Traumatize", Hand);
        let draw = put(&mut g, P, "Opportunity", Hand);
        put(&mut g, p, "Island", Library);
        let nine = g.state.players[p.index()].library.to_vec();
        cast(&mut g, spell, Some(Target::Player(p)));
        cast(&mut g, draw, Some(Target::Player(p)));
        passes(&mut g);
        assert_eq!(g.library_card_count(p), 5);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 4);
        assert_eq!(g.state.players[p.other().index()].cards_drawn_this_turn, 0);
        settle(&mut g);
        assert_eq!(g.library_card_count(p), 3);
        for (i, &card) in nine.iter().enumerate() {
            assert_eq!(
                g.object_view(card).zone,
                match i {
                    0..=2 => Library,
                    3..=4 => Graveyard,
                    _ => Hand,
                }
            );
        }
        assert_eq!(g.library_card_count(p.other()), 8);
    }
}
