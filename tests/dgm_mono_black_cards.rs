use crate::{activation, flows::advance, forks::branch, passes, support::*};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::engine::*;

#[test]
fn scriveners_replace_only_draws_that_start_with_no_cards_in_hand() {
    for (count, held, drawn, life) in [(1, true, 2, 20), (1, false, 3, 19), (2, false, 4, 18)] {
        let mut g = scenario(P);
        let mut sources = Vec::new();
        for _ in 0..count {
            let id = put(&mut g, P, "Blood Scrivener", Battlefield);
            assert_eq!(stats(&g, id), (2, 1));
            sources.push(g.object_ref(id));
        }
        if held {
            put(&mut g, P, "Forest", Hand);
        }
        let spell = put(&mut g, P, "Divination", Hand);
        let previous = g.library_card_count(P);
        cast(&mut g, spell, None);
        passes(&mut g);
        if count == 2 {
            assert_eq!(
                g.observe(P).draw_replacement.unwrap().empty_hand_sources,
                sources
            );
            branch(
                &mut g,
                Action::ChooseEmptyHandDrawReplacement { source: sources[1] },
            );
        }
        settle(&mut g);
        assert_eq!(g.state.players[0].life, life);
        assert_eq!(g.library_card_count(P) + drawn, previous);
        assert_eq!(g.hand_count(P), drawn + usize::from(held));
        assert!(g.observe(Q).known_hand.is_empty());
    }
}

#[test]
fn crypt_incursion_checks_each_arrival_in_the_selected_graveyard() {
    for target in [P, Q] {
        let mut g = scenario(P);
        let creature = put(&mut g, target, "Blood Scrivener", Graveyard);
        let late = put(&mut g, target, "Ornithopter", Hand);
        let other = put(&mut g, target.other(), "Bear Cub", Graveyard);
        let land = put(&mut g, target, "Forest", Graveyard);
        let spell = put(&mut g, P, "Crypt Incursion", Hand);
        cast(&mut g, spell, Some(Target::Player(target)));
        g.move_object(late, Graveyard);
        let mut replaced = g.clone();
        let protected = g.object_ref(creature);
        with_prevented_zone_move(protected, || settle(&mut replaced));
        assert_eq!(replaced.object_view(creature).zone, Graveyard);
        assert_eq!(replaced.object_view(late).zone, Exile);
        assert_eq!(replaced.state.players[0].life, 23);
        settle(&mut g);
        for id in [creature, late] {
            assert_eq!(g.object_view(id).zone, Exile);
        }
        for id in [other, land] {
            assert_eq!(g.object_view(id).zone, Graveyard);
        }
        assert_eq!(g.state.players[0].life, 26);
        assert_eq!(g.state.players[1].life, 20);
    }
}

#[test]
fn torturer_taps_to_drain_an_opponent_even_empty_and_replays_only_the_random_reveal() {
    for empty in [true, false] {
        let mut g = scenario(P);
        let rogue = put(&mut g, P, "Hired Torturer", Battlefield);
        assert_eq!(stats(&g, rogue), (2, 3));
        let mut combat = g.clone();
        advance(&mut combat, |g| g.state.pending == Pending::Attackers);
        reject(&mut combat, Action::Attack { card: rogue });
        let mut hand = Vec::new();
        if !empty {
            for name in ["Forest", "Island", "Shock"] {
                hand.push(put(&mut g, Q, name, Hand));
            }
        }
        let payment = [0, 0, 1, 0, 0, 3];
        g.state.players[0].mana = payment;
        act(&mut g, activation(rogue, 0));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        branch(&mut g, Action::PayCosts { payment });
        assert!(g.object_view(rogue).tapped);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.state.players[1].life, 20);
        assert!(g.observe(P).known_hand.is_empty());
        act(&mut g, Action::Pass);
        let before = g.snapshot();
        branch(&mut g, Action::Pass);
        let after = g.snapshot();
        assert_eq!(g.state.players[1].life, 18);
        let view = g.observe(P);
        assert_eq!(view.zone_reveals.len(), usize::from(!empty));
        assert_eq!(view.known_hand.len(), usize::from(!empty));
        assert_eq!(view.known_hand, g.observe(Q).known_hand);
        for id in hand {
            assert_eq!(g.object_view(id).zone, Hand);
            assert_eq!(
                view.objects.iter().any(|o| o.id == id),
                view.known_hand[0].card == id
            );
        }
        g.restore(&before).unwrap();
        act(&mut g, Action::Pass);
        assert_eq!(g.snapshot(), after);
        act(&mut g, Action::Pass);
        assert!(g.observe(P).zone_reveals.is_empty());
    }
}
