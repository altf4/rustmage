//! Cohort taps and the two ways to make a tapped Zombie.
use crate::{
    iko::{aim, branch},
    ogw_br_cards::*,
    support::*,
};
use rustmage_core::{cards::*, engine::*};

fn cohort(name: &str, size: (i128, i128), target: Option<Target>) -> (Game, CardId, CardId) {
    let mut g = scenario(P);
    let source = ogw(&mut g, P, name, Zone::Battlefield);
    assert_eq!(stats(&g, source), size, "{name}");
    assert!(g.has_subtype(source, "Ally"));
    let other = put(&mut g, Q, "Makindi Aeronaut", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activation(source, 0));
    let helper = put(&mut g, P, "Universal Automaton", Zone::Hand);
    cast(&mut g, helper, None);
    settle(&mut g);
    assert!(g.state.objects[helper as usize].summoning_sick);
    g.state.objects[source as usize].summoning_sick = true;
    reject(&mut g, activation(source, 0));
    g.state.objects[source as usize].summoning_sick = false;
    g.state.players[0].mana = [0; 6];
    act(&mut g, activation(source, 0));
    if let Some(target) = target {
        reject(&mut g, aim_at(Target::Player(P)));
        reject(&mut g, aim_at(Target::Card(other)));
        aim(&mut g, target);
    }
    for id in [source, other, bear] {
        let wrong = cost(&g, id);
        reject(&mut g, wrong);
    }
    let tap = cost(&g, helper);
    branch(&mut g, tap);
    finish_payment(&mut g);
    assert!(g.object_view(source).tapped && g.object_view(helper).tapped);
    assert!(!g.object_view(other).tapped && !g.object_view(bear).tapped);
    (g, source, helper)
}

#[test]
fn flameseeker_discards_only_on_resolution_and_requires_a_real_discard_to_draw() {
    let (mut g, _, helper) = cohort("Akoum Flameseeker", (3, 2), None);
    let top = g.top_library_card(P).unwrap();
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(empty.top_library_card(P), Some(top));
    assert_eq!(empty.hand_count(P), 0);
    g.move_object(helper, Zone::Exile);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    let card = put(&mut g, P, "Fiery Temper", Zone::Hand);
    let spare = put(&mut g, P, "Island", Zone::Hand);
    passes(&mut g);
    assert!(
        g.observe(Q)
            .objects
            .iter()
            .all(|o| o.id != card && o.id != spare)
    );
    branch(&mut g, Action::Discard { card });
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.object_view(spare).zone, Zone::Hand);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    passes(&mut g);
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn dranas_chosen_and_null_caller_make_tapped_zombies_from_distinct_costs() {
    for drana in [false, true] {
        let mut g = if drana {
            cohort("Drana's Chosen", (2, 2), None).0
        } else {
            let mut g = scenario(P);
            let source = enter(&mut g, "Null Caller");
            assert_eq!(stats(&g, source), (2, 4));
            let land = put(&mut g, P, "Mountain", Zone::Graveyard);
            let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
            reject(&mut g, activation(source, 0));
            let own = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
            g.state.players[0].mana = [0, 0, 1, 0, 0, 3];
            act(&mut g, activation(source, 0));
            for id in [land, enemy] {
                let invalid = cost(&g, id);
                reject(&mut g, invalid);
            }
            let exile = cost(&g, own);
            act(&mut g, exile);
            finish_payment(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert_eq!(g.object_view(own).zone, Zone::Exile);
            assert!(!g.object_view(source).tapped);
            g
        };
        assert_eq!(g.controlled_token_ids(P).count(), 0);
        if drana {
            put(&mut g, P, "Anointed Procession", Zone::Battlefield);
        }
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(P).count(), if drana { 2 } else { 1 });
        for id in g.controlled_token_ids(P) {
            assert!(g.object_view(id).tapped && g.has_subtype(id, "Zombie"));
            assert_eq!(g.object_view(id).colors, colors::BLACK);
            assert_eq!(stats(&g, id), (2, 2));
        }
    }
}

#[test]
fn soothsayer_draws_and_loses_life_after_the_helper_tap_trigger() {
    let (mut g, _, _) = cohort("Malakir Soothsayer", (4, 4), None);
    settle(&mut g);
    assert_eq!((g.hand_count(P), g.state.players[0].life), (1, 19));
    let mut g = scenario(Q);
    let source = ogw(&mut g, Q, "Malakir Soothsayer", Zone::Battlefield);
    let helper = put(&mut g, Q, "Vampire Envoy", Zone::Hand);
    cast(&mut g, helper, None);
    settle(&mut g);
    act(&mut g, activation(source, 0));
    let tap = cost(&g, helper);
    act(&mut g, tap);
    finish_payment(&mut g);
    passes(&mut g);
    assert_eq!((g.hand_count(Q), g.state.players[1].life), (0, 21));
    settle(&mut g);
    assert_eq!((g.hand_count(Q), g.state.players[1].life), (1, 20));
    assert_eq!(g.hand_count(P), 0);
}

#[test]
fn commando_deals_damage_to_an_opponent_or_planeswalker_but_chainmage_causes_life_loss() {
    for (name, size, damage, life) in [
        ("Zada's Commando", (2, 1), 1, 19),
        ("Zulaport Chainmage", (4, 2), 0, 18),
    ] {
        let (mut g, source, _) = cohort(name, size, Some(Target::Player(Q)));
        settle(&mut g);
        assert_eq!(
            g.keywords(source).contains(Keywords::FIRST_STRIKE),
            damage == 1
        );
        assert_eq!(g.state.players[1].life, life);
        assert_eq!(g.state.players[1].damage_received_this_turn, damage);
    }
    let mut g = scenario(P);
    let commando = ogw(&mut g, P, "Zada's Commando", Zone::Battlefield);
    let chainmage = ogw(&mut g, P, "Zulaport Chainmage", Zone::Battlefield);
    let walker = put(&mut g, P, "Narset, Parter of Veils", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    reject(&mut g, activation(chainmage, 0));
    act(&mut g, activation(commando, 0));
    reject(&mut g, aim_at(Target::Player(Q)));
    aim(&mut g, Target::Card(walker));
    let tap = cost(&g, chainmage);
    act(&mut g, tap);
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
}
