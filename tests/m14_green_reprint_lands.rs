//! Library choices, cast triggers and land entries on green M14 reprints.
use crate::{
    flows::advance,
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand, Library, Stack};
use rustmage_core::{cards::*, engine::*};

#[test]
fn lay_of_the_land_reveals_only_the_chosen_basic_and_shuffles_even_on_a_miss() {
    let mut g = scenario(P);
    let [land, other, nonbasic] =
        ["Wastes", "Island", "Jetmir's Garden"].map(|name| put(&mut g, P, name, Library));
    let search = put(&mut g, P, "Lay of the Land", Hand);
    cast(&mut g, search, None);
    passes(&mut g);
    assert!(g.observe(P).search_choice.is_some());
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    let rng = g.state.rng;
    let parent = g.snapshot();
    for chosen in [false, true] {
        let mut child = g.clone();
        if chosen {
            branch(&mut child, Action::ChooseSearch { card: land });
            reject(&mut child, Action::ChooseSearch { card: other });
        }
        if child.legal_actions().contains(&Action::FinishSearch) {
            branch(&mut child, Action::FinishSearch);
        }
        settle(&mut child);
        assert_ne!(child.state.rng, rng);
        assert_eq!(
            child.library_card_count(P),
            g.library_card_count(P) - usize::from(chosen)
        );
        assert_eq!(
            child.object_view(land).zone,
            if chosen { Hand } else { Library }
        );
        let public = child.observe(Q);
        assert_eq!(
            public.known_hand,
            chosen.then(|| child.object_ref(land)).as_slice()
        );
        for id in [other, nonbasic] {
            assert_eq!(child.object_view(id).zone, Library);
        }
        assert_eq!(g.snapshot(), parent);
    }
}

fn resolve_cast_trigger(g: &mut Game, spell: CardId, countered: bool) {
    assert_eq!(g.state.stack.len(), 2);
    if countered {
        let cancel = put(g, Q, "Cancel", Hand);
        act(g, Action::Pass);
        cast(g, cancel, Some(Target::Spell(spell)));
        assert_eq!(g.state.stack.len(), 3);
        passes(g);
        assert_eq!(g.object_view(spell).zone, Graveyard);
        assert_eq!(g.state.stack.len(), 1);
    }
    passes(g);
    assert_eq!(
        g.object_view(spell).zone,
        if countered { Graveyard } else { Stack }
    );
}

#[test]
fn primeval_bounty_rewards_both_cast_types_before_the_spell_even_if_countered() {
    for countered in [false, true] {
        let mut g = scenario(P);
        let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
        let [bounty, cub, draw] =
            ["Primeval Bounty", "Bear Cub", "Divination"].map(|name| put(&mut g, P, name, Hand));
        g.state.players[0].mana = [0, 0, 0, 0, 1, 5];
        cast(&mut g, bounty, None);
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        g.state.players[0].mana = [8; 6];
        cast(&mut g, cub, None);
        assert_eq!(g.controlled_token_ids(P).count(), 0);
        resolve_cast_trigger(&mut g, cub, countered);
        let tokens: Vec<_> = g.controlled_token_ids(P).collect();
        assert_eq!(tokens.len(), 1);
        let beast = tokens[0];
        assert!(g.has_subtype(beast, "Beast"));
        assert_eq!(stats(&g, beast), (3, 3));
        assert_eq!(g.object_view(beast).colors, colors::GREEN);
        settle(&mut g);
        assert_eq!(
            g.object_view(cub).zone,
            if countered { Graveyard } else { Battlefield }
        );
        cast(&mut g, draw, None);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        aim(&mut g, Target::Card(beast));
        assert_eq!(g.counter_count(beast, CounterKind::PlusOne), 0);
        resolve_cast_trigger(&mut g, draw, countered);
        assert_eq!(g.counter_count(beast, CounterKind::PlusOne), 3);
        assert_eq!(stats(&g, beast), (6, 6));
        assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 0);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        settle(&mut g);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if countered { 0 } else { 2 }
        );
        assert_eq!(g.controlled_token_ids(P).count(), 1);
    }
}

#[test]
fn primeval_bounty_without_a_friendly_target_ignores_foreign_spells_and_lands() {
    let mut g = scenario(P);
    put(&mut g, P, "Primeval Bounty", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    let draw = put(&mut g, P, "Divination", Hand);
    cast(&mut g, draw, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 0);
    g.finish_cleanup();
    advance(&mut g, |g| {
        g.state.step == Step::Main1 && g.state.active == Q
    });
    put(&mut g, P, "Grizzly Bears", Battlefield);
    let land = put(&mut g, Q, "Forest", Hand);
    branch(&mut g, Action::PlayLand { card: land });
    assert!(g.state.stack.is_empty());
    assert_eq!(g.state.players[0].life, 20);
    g.state.players[1].mana = [8; 6];
    for name in ["Bear Cub", "Divination"] {
        let spell = put(&mut g, Q, name, Hand);
        cast(&mut g, spell, None);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
    }
    assert_eq!(g.controlled_token_ids(P).count(), 0);
}

#[test]
fn sporemound_and_primeval_bounty_trigger_in_either_order_on_direct_land_entry() {
    let mut g = scenario(P);
    let fungus = put(&mut g, P, "Sporemound", Battlefield);
    let bounty = put(&mut g, P, "Primeval Bounty", Battlefield);
    let search = put(&mut g, P, "Nature's Lore", Hand);
    let forest = put(&mut g, P, "Forest", Library);
    let basic = put(&mut g, P, "Island", Hand);
    cast(&mut g, search, None);
    aim(&mut g, Target::Card(fungus));
    passes(&mut g);
    assert_eq!(g.counter_count(fungus, CounterKind::PlusOne), 3);
    passes(&mut g);
    branch(&mut g, Action::ChooseSearch { card: forest });
    if g.legal_actions().contains(&Action::FinishSearch) {
        branch(&mut g, Action::FinishSearch);
    }
    assert_eq!(g.object_view(forest).zone, Battlefield);
    let orders: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::PutTrigger { .. }))
        .collect();
    assert_eq!(orders.len(), 2);
    for first in orders {
        let mut child = g.clone();
        branch(&mut child, first);
        advance(&mut child, |g| {
            g.state.pending == Pending::Priority && g.state.stack.len() == 2
        });
        let top = child.state.stack.last().unwrap().source.unwrap().id;
        assert!([bounty, fungus].contains(&top));
        passes(&mut child);
        assert_eq!(
            child.state.players[0].life,
            if top == bounty { 23 } else { 20 }
        );
        assert_eq!(
            child.controlled_token_ids(P).count(),
            usize::from(top == fungus)
        );
        passes(&mut child);
        assert_eq!(child.state.players[0].life, 23);
        let tokens: Vec<_> = child.controlled_token_ids(P).collect();
        assert_eq!(tokens.len(), 1);
        let saproling = tokens[0];
        assert!(child.has_subtype(saproling, "Saproling"));
        assert_eq!(child.object_view(saproling).colors, colors::GREEN);
        assert_eq!(stats(&child, saproling), (1, 1));
        assert!(
            child
                .legal_actions()
                .contains(&Action::PlayLand { card: basic })
        );
    }
}

#[test]
fn verdant_haven_gains_no_life_if_its_land_returns_to_hand_before_resolution() {
    for controller in [P, Q] {
        let mut g = scenario(P);
        let forest = put(&mut g, controller, "Forest", Battlefield);
        let aura = put(&mut g, P, "Verdant Haven", Hand);
        let bounce = put(&mut g, Q, "Boomerang", Hand);
        cast(&mut g, aura, Some(Target::Card(forest)));
        act(&mut g, Action::Pass);
        cast(&mut g, bounce, Some(Target::Card(forest)));
        passes(&mut g);
        assert_eq!(g.object_view(forest).zone, Hand);
        assert_eq!(g.object_view(aura).zone, Stack);
        settle(&mut g);
        assert_eq!(g.object_view(aura).zone, Graveyard);
        assert_eq!(g.object_view(aura).attached_to, None);
        assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 20));
    }
}
