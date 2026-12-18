//! Escape casting, separate entry triggers, prevention and graveyard restrictions.
use super::d_library::{P, Q, passes, play, target, use_ability};
use crate::flows;
use crate::support::*;
use crate::thb::{aim, branch, escape_action, pay_escape};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const KROXA: &str = "Kroxa, Titan of Death's Hunger";
const URO: &str = "Uro, Titan of Nature's Wrath";
const HYDRA: &str = "Polukranos, Unchained";

fn escaped(name: &str, price: Mana, count: usize) -> (Game, CardId) {
    let mut g = scenario(P);
    let card = put(&mut g, P, name, Zone::Graveyard);
    let action = escape_action(&g, card, None);
    let mut fuel: Vec<_> = (1..count)
        .map(|_| put(&mut g, P, "Island", Zone::Graveyard))
        .collect();
    put(&mut g, Q, "Forest", Zone::Graveyard);
    reject(&mut g, action.clone());
    fuel.push(put(&mut g, P, "Island", Zone::Graveyard));
    for (index, &required) in price.iter().enumerate() {
        if required > 0 {
            g.state.players[P.index()].mana = price;
            g.state.players[P.index()].mana[index] -= 1;
            reject(&mut g, action.clone());
        }
    }
    g.state.players[P.index()].mana = price;
    branch(&mut g, action);
    pay_escape(&mut g, &fuel);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(fuel.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
    assert!(g.object_view(card).escaped);
    (g, card)
}

fn order_titan_triggers(g: &mut Game) {
    passes(g);
    let choices = g.legal_actions();
    assert_eq!(
        choices
            .iter()
            .filter(|a| matches!(a, Action::PutTrigger { .. }))
            .count(),
        2
    );
    flows::advance(g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.state.stack.len(), 2);
}

#[test]
fn kroxa_sacrifices_even_when_reanimated_and_life_depends_on_the_actual_discard() {
    for (name, life) in [
        (Some("Shock"), 20),
        (Some("Scene of the Crime"), 17),
        (None, 17),
    ] {
        let mut g = scenario(P);
        let pick = name.map(|name| put(&mut g, Q, name, Zone::Hand));
        if pick.is_some() {
            put(&mut g, Q, "Island", Zone::Hand);
        }
        let titan = play(&mut g, KROXA, None);
        order_titan_triggers(&mut g);
        if let Some(card) = pick {
            flows::checkpoint(&mut g, Action::Discard { card });
            assert_eq!(g.actor(), Some(Q));
            branch(&mut g, Action::Discard { card });
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
        flows::resolve(&mut g);
        assert_eq!(g.object_view(titan).zone, Zone::Graveyard);
        assert_eq!(g.state.players[Q.index()].life, life);
    }
    let mut g = scenario(P);
    let titan = put(&mut g, P, KROXA, Zone::Graveyard);
    play(&mut g, "Zombify", Some(Target::Card(titan)));
    flows::resolve(&mut g);
    assert_eq!(g.object_view(titan).zone, Zone::Graveyard);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn kroxa_survives_escape_and_attacks_for_another_discard() {
    let (mut g, titan) = escaped(KROXA, [0, 0, 2, 2, 0, 0], 5);
    order_titan_triggers(&mut g);
    flows::resolve(&mut g);
    assert!(g.on_battlefield(titan));
    assert_eq!(stats(&g, titan), (6, 6));
    assert_eq!(g.state.players[Q.index()].life, 17);
    g.finish_cleanup();
    g.finish_cleanup();
    let card = put(&mut g, Q, "Forest", Zone::Hand);
    put(&mut g, Q, "Shock", Zone::Hand);
    flows::attack(&mut g, titan);
    flows::choose_when_ready(&mut g, Action::Discard { card });
    flows::resolve(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.state.players[Q.index()].life, 14);
}

fn land_decision(g: &mut Game, top: CardId, life: i128, accept: bool) {
    flows::checkpoint(g, Action::DeclineHandEntry);
    assert_eq!(g.state.players[P.index()].life, life);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    let put = Action::PutHandLand {
        object: g.object_ref(top),
    };
    assert!(g.legal_actions().contains(&put));
    branch(
        g,
        if accept {
            put
        } else {
            Action::DeclineHandEntry
        },
    );
    flows::resolve(g);
    assert_eq!(
        g.object_view(top).zone,
        if accept {
            Zone::Battlefield
        } else {
            Zone::Hand
        }
    );
    assert!(!g.object_view(top).tapped);
    assert!(!g.state.land_played);
}

#[test]
fn uro_draws_before_optional_land_on_entry_and_attack_even_when_sacrificed() {
    let mut plain = scenario(P);
    let top = put(&mut plain, P, "Island", Zone::Library);
    let titan = play(&mut plain, URO, None);
    order_titan_triggers(&mut plain);
    land_decision(&mut plain, top, 23, true);
    assert_eq!(plain.object_view(titan).zone, Zone::Graveyard);
    let (mut g, titan) = escaped(URO, [0, 2, 0, 0, 2, 0], 5);
    let top = g.top_library_card(P).unwrap();
    order_titan_triggers(&mut g);
    land_decision(&mut g, top, 23, false);
    assert!(g.on_battlefield(titan));
    assert_eq!(stats(&g, titan), (6, 6));
    g.finish_cleanup();
    g.finish_cleanup();
    flows::attack(&mut g, titan);
    let fresh = g.top_library_card(P).unwrap();
    land_decision(&mut g, fresh, 26, true);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
}

#[test]
fn kunoros_shuts_off_both_players_casts_and_creature_returns_but_allows_artifacts() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let hound = put(
            &mut g,
            owner,
            "Kunoros, Hound of Athreos",
            Zone::Battlefield,
        );
        assert!(
            g.keywords(hound).contains(
                Keywords::VIGILANCE
                    .union(Keywords::MENACE)
                    .union(Keywords::LIFELINK)
            )
        );
        let titan = put(&mut g, P, KROXA, Zone::Graveyard);
        let flash = put(&mut g, P, "Think Twice", Zone::Graveyard);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
        let relic = put(&mut g, P, "Goldvein Pick", Zone::Graveyard);
        let from_deck = put(&mut g, P, "Bear Cub", Zone::Library);
        for _ in 0..5 {
            put(&mut g, P, "Island", Zone::Graveyard);
        }
        let route = escape_action(&g, titan, None);
        let flashback = Action::AnnounceFlashback { card: flash };
        reject(&mut g, route.clone());
        reject(&mut g, flashback.clone());
        assert!(!g.move_object(bear, Zone::Battlefield).moved);
        assert!(g.move_object(relic, Zone::Battlefield).moved);
        assert!(g.move_object(from_deck, Zone::Battlefield).moved);
        play(&mut g, "Zombify", Some(Target::Card(titan)));
        flows::resolve(&mut g);
        assert_eq!(g.object_view(titan).zone, Zone::Graveyard);
        assert_eq!(g.state.players[Q.index()].life, 20);
        g.move_object(hound, Zone::Exile);
        assert!(g.legal_actions().contains(&flashback));
        assert!(g.legal_actions().contains(&route));
        assert!(g.move_object(bear, Zone::Battlefield).moved);
    }
}

#[test]
fn polukranos_fights_another_creature_and_spends_counters_instead_of_taking_damage() {
    let mut g = scenario(P);
    let hydra = play(&mut g, HYDRA, None);
    settle(&mut g);
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 6);
    let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 1, 0, 1, 1];
    flows::announce_activation(&mut g, hydra, 0);
    reject(&mut g, target(hydra));
    assert!(g.legal_actions().contains(&target(ally)));
    aim(&mut g, Target::Card(foe));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(stats(&g, hydra), (4, 4));
    assert_eq!(g.object_view(hydra).damage, 0);
    g.state.players[P.index()].mana = [0, 0, 1, 0, 1, 1];
    use_ability(&mut g, hydra, 0, &[Target::Card(ally)]);
    settle(&mut g);
    assert_eq!(stats(&g, hydra), (1, 1));
    assert_eq!(g.object_view(ally).zone, Zone::Graveyard);
    let (mut g, hydra) = escaped(HYDRA, [0, 0, 1, 0, 1, 4], 6);
    settle(&mut g);
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 12);
    assert_eq!(stats(&g, hydra), (12, 12));
    let dealer = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(dealer),
        target: Target::Card(hydra),
        amount: 3,
        combat: false,
        preventable: false,
    }]);
    g.advance_replacements(true);
    assert_eq!(g.object_view(hydra).damage, 3);
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 9);
}

#[test]
fn breach_grants_both_titans_a_three_card_escape_that_keeps_them_in_play() {
    for (name, price) in [(KROXA, [0, 0, 1, 1, 0, 0]), (URO, [0, 1, 0, 0, 1, 1])] {
        let mut g = scenario(P);
        let breach = put(&mut g, P, "Underworld Breach", Zone::Battlefield);
        let titan = put(&mut g, P, name, Zone::Graveyard);
        let fuel = [0; 3].map(|_| put(&mut g, P, "Island", Zone::Graveyard));
        let native = escape_action(&g, titan, None);
        reject(&mut g, native);
        g.state.players[P.index()].mana = price;
        let grant = escape_action(&g, titan, Some(3));
        branch(&mut g, grant);
        pay_escape(&mut g, &fuel);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        assert!(fuel.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
        let cast = g.state.stack.last().unwrap().cast.as_ref().unwrap();
        assert_eq!(cast.method, CastMethod::GrantedEscape(3));
        assert_eq!(cast.payment, price);
        // Losing Breach before resolution must not erase how the Titan was cast.
        g.move_object(breach, Zone::Graveyard);
        order_titan_triggers(&mut g);
        let entry = g.object_ref(titan);
        if name == URO {
            let top = g.top_library_card(P).unwrap();
            land_decision(&mut g, top, 23, false);
        } else {
            flows::resolve(&mut g);
            assert_eq!(g.state.players[Q.index()].life, 17);
        }
        assert_eq!(g.object_ref(titan), entry);
        assert!(g.on_battlefield(titan) && g.object_view(titan).escaped);
        assert_eq!(stats(&g, titan), (6, 6));
    }
}
