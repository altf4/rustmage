//! Enchantment entry, simultaneous taps and life gain as an event or a threshold.
use crate::{
    flows::{advance, start_step},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn angels(g: &Game, count: usize) {
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), count);
    for id in tokens {
        let angel = g.object_view(id);
        assert_eq!(
            (angel.kinds, angel.colors, angel.power, angel.toughness),
            (CREATURE_KIND, colors::WHITE, 4, 4)
        );
        assert!(angel.has_subtype("Angel") && angel.keywords.contains(Keywords::FLYING));
        assert!(!angel.keywords.contains(Keywords::VIGILANCE));
        assert!(!angel.tapped);
    }
}

#[test]
fn chosen_and_claustrophobia_resolve_in_either_order_and_move_to_one_new_cat() {
    let mut g = scenario(P);
    put(&mut g, P, "Doubling Season", Battlefield);
    let chosen = put(&mut g, P, "Ajani's Chosen", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    let charge = put(&mut g, P, "Zephyr Charge", Hand);
    cast(&mut g, charge, None);
    settle(&mut g);
    assert_eq!(stats(&g, chosen), (3, 3));
    let old: Vec<_> = g
        .controlled_token_ids(P)
        .map(|id| g.object_ref(id))
        .collect();
    assert_eq!(old.len(), 2);
    let aura = put(&mut g, P, "Claustrophobia", Hand);
    cast(&mut g, aura, Some(Target::Card(enemy)));
    passes(&mut g);
    let orders: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::PutTrigger { .. }))
        .collect();
    assert_eq!(orders.len(), 2);
    let mut seen = [false; 2];
    for order in orders {
        let mut child = g.clone();
        branch(&mut child, order);
        advance(&mut child, |g| {
            g.state.pending == Pending::Priority && g.state.stack.len() == 2
        });
        let cats_first = child.state.stack.last().unwrap().source.unwrap().id == chosen;
        seen[usize::from(cats_first)] = true;
        child.move_object(chosen, Graveyard);
        advance(&mut child, |g| {
            matches!(g.state.pending, Pending::EffectChoice { .. })
        });
        let offer = child.observe(P).effect_choice.unwrap();
        assert!(offer.optional);
        assert_eq!(offer.candidates.len(), 2);
        reject(&mut child, Action::ChooseEffectObject { object: old[0] });
        let mut keep = child.clone();
        branch(&mut keep, Action::ChooseOptional { accept: false });
        settle(&mut keep);
        assert_eq!(
            keep.object_view(aura).attached_to,
            Some(keep.object_ref(enemy))
        );
        assert!(keep.object_view(enemy).tapped);
        for &object in &offer.candidates {
            let mut selected = child.clone();
            let cat = selected.object_view(object.card);
            assert!(cat.has_subtype("Cat") && cat.is_token());
            assert_eq!(
                (cat.kinds, cat.colors, cat.power, cat.toughness),
                (CREATURE_KIND, colors::WHITE, 2, 2)
            );
            branch(&mut selected, Action::ChooseEffectObject { object });
            settle(&mut selected);
            assert_eq!(selected.object_view(aura).attached_to, Some(object));
            assert_eq!(selected.object_view(object.card).tapped, cats_first);
            assert_eq!(selected.object_view(enemy).tapped, !cats_first);
        }
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn accord_counts_gross_life_before_its_entry_but_never_late_at_the_end_step() {
    for active in [P, Q] {
        for amount in [3, 4, 8] {
            let mut g = scenario(P);
            g.gain_life(P, 2);
            let accord = put(&mut g, P, "Angelic Accord", Hand);
            cast(&mut g, accord, None);
            settle(&mut g);
            g.gain_life(P, amount - 2);
            g.lose_life(P, amount + 1);
            assert_eq!(g.state.players[0].life, 19);
            g.state.active = active;
            start_step(&mut g, Step::End);
            assert_eq!(g.state.stack.len(), usize::from(amount >= 4));
            g.gain_life(P, 1);
            settle(&mut g);
            angels(&g, usize::from(amount >= 4));
        }
    }
}

#[test]
fn archangel_rewards_each_gain_once_and_places_counters_only_on_current_allies() {
    let mut g = scenario(P);
    let angel = put(&mut g, P, "Archangel of Thune", Battlefield);
    let first = put(&mut g, P, "Bear Cub", Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, angel), (3, 4));
    assert!(
        g.keywords(angel)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    let spell = put(&mut g, P, "Congregate", Hand);
    cast(&mut g, spell, Some(Target::Player(P)));
    passes(&mut g);
    assert_eq!(g.state.players[0].life, 26);
    assert_eq!(g.state.stack.len(), 1);
    g.change_controller(g.object_ref(first), Q);
    g.change_controller(g.object_ref(other), P);
    settle(&mut g);
    g.gain_life(Q, 3);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.gain_life(P, 1);
    g.prepare_triggers();
    settle(&mut g);
    for id in [angel, other] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 2);
    }
    assert_eq!(g.counter_count(first, CounterKind::PlusOne), 0);
}

#[test]
fn lifelink_can_save_a_blocker_through_path_of_bravery_before_archangel_counters() {
    for with_path in [false, true] {
        let mut g = scenario(Q);
        g.state.players[0].life = 17;
        let angel = put(&mut g, P, "Archangel of Thune", Battlefield);
        let ally = put(&mut g, P, "Bear Cub", Battlefield);
        let hits = [(); 2].map(|_| put(&mut g, Q, "Bear Cub", Battlefield));
        if with_path {
            put(&mut g, P, "Path of Bravery", Battlefield);
        }
        assert_eq!(stats(&g, ally), (2, 2));
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        for card in hits {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        for (attacker, blocker) in hits.into_iter().zip([angel, ally]) {
            act(&mut g, Action::Block { attacker, blocker });
        }
        act(&mut g, Action::FinishBlockers);
        advance(&mut g, |g| !g.state.stack.is_empty());
        assert_eq!(g.state.players[0].life, 20);
        assert_eq!(g.on_battlefield(ally), with_path);
        if with_path {
            assert_eq!(stats(&g, ally), (3, 3));
            assert_eq!(g.object_view(ally).damage, 2);
        }
        settle(&mut g);
        assert_eq!(g.counter_count(angel, CounterKind::PlusOne), 1);
        assert_eq!(
            g.counter_count(ally, CounterKind::PlusOne),
            u64::from(with_path)
        );
    }
}

#[test]
fn path_gains_once_for_attackers_still_attacking_and_loses_the_bonus_below_starting_life() {
    let mut g = scenario(P);
    put(&mut g, P, "Path of Bravery", Battlefield);
    let cat = put(&mut g, P, "Ajani's Pridemate", Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    let team = [(); 3].map(|_| put(&mut g, P, "Bear Cub", Battlefield));
    assert_eq!(stats(&g, team[0]), (3, 3));
    assert_eq!(stats(&g, other), (2, 2));
    g.lose_life(P, 2);
    assert_eq!(stats(&g, team[0]), (2, 2));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in team {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(team[0], Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(stats(&g, team[1]), (3, 3));
    assert_eq!(g.counter_count(cat, CounterKind::PlusOne), 1);
}

#[test]
fn invocation_taps_a_chosen_set_together_and_counts_it_before_token_doubling() {
    for doubled in [false, true] {
        let mut g = scenario(P);
        if doubled {
            put(&mut g, P, "Doubling Season", Battlefield);
        }
        let sick = put(&mut g, P, "Suntail Hawk", Hand);
        cast(&mut g, sick, None);
        settle(&mut g);
        let ready = put(&mut g, P, "Bear Cub", Battlefield);
        let busy = put(&mut g, P, "Soulmender", Battlefield);
        g.state.objects[busy as usize].tapped = true;
        let other = put(&mut g, Q, "Bear Cub", Battlefield);
        let spell = put(&mut g, P, "Devout Invocation", Hand);
        cast(&mut g, spell, None);
        passes(&mut g);
        for card in [busy, other] {
            let object = g.object_ref(card);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        let mut none = g.clone();
        branch(&mut none, Action::FinishEffectChoice);
        settle(&mut none);
        angels(&none, 0);
        for card in [sick, ready] {
            let object = g.object_ref(card);
            branch(&mut g, Action::ChooseEffectObject { object });
            assert!(!g.object_view(card).tapped);
        }
        reject(&mut g, Action::Pass);
        branch(&mut g, Action::FinishEffectChoice);
        settle(&mut g);
        assert!(g.object_view(sick).tapped && g.object_view(ready).tapped);
        assert!(!g.object_view(other).tapped);
        angels(&g, if doubled { 4 } else { 2 });
    }
}

#[test]
fn sovereign_replaces_only_new_opposing_creature_entries_including_tokens() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let previous = put(&mut g, p, "Bear Cub", Battlefield);
        let sovereign = put(&mut g, P, "Imposing Sovereign", Battlefield);
        assert_eq!(stats(&g, sovereign), (2, 1));
        let [bear, hive, charge] =
            ["Bear Cub", "Hive Stirrings", "Zephyr Charge"].map(|name| put(&mut g, p, name, Hand));
        for card in [bear, hive, charge] {
            cast(&mut g, card, None);
            settle(&mut g);
        }
        assert!(!g.object_view(previous).tapped && !g.object_view(charge).tapped);
        assert_eq!(g.object_view(bear).tapped, p == Q);
        assert_eq!(g.controlled_token_ids(p).count(), 2);
        for id in g.controlled_token_ids(p) {
            assert_eq!(g.object_view(id).tapped, p == Q);
        }
    }
}
