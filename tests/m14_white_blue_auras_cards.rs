//! Distinguish the Aura's controller, the enchanted creature and the controller of a granted ability.
use crate::{
    activation,
    flows::start_step,
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn enchant(g: &mut Game, name: &str, host: CardId) -> CardId {
    let aura = put(g, P, name, Hand);
    cast(g, aura, Some(Target::Card(host)));
    settle(g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
    aura
}

#[test]
fn blessing_follows_the_last_bearer_on_resolution_then_keeps_each_pump_on_that_creature() {
    let mut g = scenario(P);
    let first = put(&mut g, Q, "Bear Cub", Battlefield);
    let second = put(&mut g, P, "Hill Giant", Battlefield);
    let aura = enchant(&mut g, "Blessing", first);
    let shift = put(&mut g, P, "Aura Finesse", Hand);
    let bounce = put(&mut g, P, "Disperse", Hand);
    let mut wrong = g.clone();
    act(&mut wrong, Action::Pass);
    reject(&mut wrong, activation(aura, 0));
    g.state.players[0].mana = [3, 2, 0, 0, 0, 1];
    act(&mut g, activation(aura, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, first), (3, 3));
    for _ in 0..2 {
        act(&mut g, activation(aura, 0));
        pay(&mut g);
    }
    announce(&mut g, shift, &[Target::Card(aura), Target::Card(second)]);
    passes(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(second)));
    cast(&mut g, bounce, Some(Target::Card(aura)));
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Hand);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&g, first), (3, 3));
    assert_eq!(stats(&g, second), (5, 5));
    g.finish_cleanup();
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(stats(&g, second), (3, 3));
}

#[test]
fn indestructibility_covers_any_permanent_and_survives_a_sweep_only_through_its_bearer() {
    let mut g = scenario(P);
    let land = put(&mut g, Q, "Forest", Battlefield);
    let body = put(&mut g, P, "Bear Cub", Battlefield);
    let first = enchant(&mut g, "Indestructibility", land);
    let second = enchant(&mut g, "Indestructibility", body);
    for id in [land, body] {
        assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
    let mut damage = g.clone();
    let shock = put(&mut damage, P, "Shock", Hand);
    cast(&mut damage, shock, Some(Target::Card(body)));
    settle(&mut damage);
    assert_eq!(damage.object_view(body).damage, 2);
    let bounce = put(&mut damage, P, "Disperse", Hand);
    cast(&mut damage, bounce, Some(Target::Card(second)));
    settle(&mut damage);
    assert_eq!(damage.object_view(body).zone, Graveyard);
    let wipe = put(&mut g, P, "Planar Cleansing", Hand);
    cast(&mut g, wipe, None);
    settle(&mut g);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    for id in [land, body] {
        assert!(g.on_battlefield(id));
        assert!(!g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn armor_sacrifices_itself_when_its_bearer_is_targeted_even_if_the_aura_is_indestructible() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Battlefield);
    let armor = enchant(&mut g, "Illusionary Armor", host);
    assert_eq!(stats(&g, host), (6, 6));
    let shield = enchant(&mut g, "Indestructibility", armor);
    assert!(g.keywords(armor).contains(Keywords::INDESTRUCTIBLE));
    let spell = put(&mut g, P, "Show of Valor", Hand);
    cast(&mut g, spell, Some(Target::Card(host)));
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.object_view(armor).zone, Graveyard);
    assert_eq!(g.object_view(shield).zone, Graveyard);
    assert_eq!(stats(&g, host), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, host), (4, 6));
}

#[test]
fn dismiss_adds_illusion_and_the_opponents_sacrifice_trigger_above_the_armor_trigger() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let armor = enchant(&mut g, "Illusionary Armor", host);
    let dream = put(&mut g, P, "Dismiss into Dream", Hand);
    cast(&mut g, dream, None);
    settle(&mut g);
    assert!(g.has_subtype(host, "Illusion") && g.has_subtype(host, "Bear"));
    assert!(!g.has_subtype(ally, "Illusion"));
    let charge = put(&mut g, Q, "Zephyr Charge", Battlefield);
    act(&mut g, Action::Pass);
    act(&mut g, activation(charge, 0));
    aim(&mut g, Target::Card(host));
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 3);
    for (i, id, controller) in [(1, armor, P), (2, host, Q)] {
        assert_eq!(g.state.stack[i].source.unwrap().id, id);
        assert_eq!(g.state.stack[i].controller, controller);
    }
    let mut saved = g.clone();
    saved.change_controller(saved.object_ref(host), P);
    assert!(!saved.has_subtype(host, "Illusion"));
    settle(&mut saved);
    assert!(saved.on_battlefield(host) && saved.keywords(host).contains(Keywords::FLYING));
    assert_eq!(saved.object_view(armor).zone, Graveyard);
    g.move_object(dream, Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(host).zone, Graveyard);
    assert_eq!(g.object_view(armor).zone, Graveyard);
}

#[test]
fn domestication_checks_water_servants_power_at_both_ends_of_its_own_end_step_trigger() {
    let mut g = scenario(P);
    let servant = put(&mut g, Q, "Water Servant", Battlefield);
    let aura = enchant(&mut g, "Domestication", servant);
    assert_eq!(g.object_view(servant).controller, P);
    assert_eq!(stats(&g, servant), (3, 4));
    let mut late = g.clone();
    start_step(&mut late, Step::End);
    assert!(late.state.stack.is_empty());
    act(&mut late, activation(servant, 0));
    pay(&mut late);
    settle(&mut late);
    assert_eq!(stats(&late, servant), (4, 3));
    assert!(late.on_battlefield(aura));
    act(&mut g, activation(servant, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, servant), (4, 3));
    let mut other = g.clone();
    other.state.active = Q;
    start_step(&mut other, Step::End);
    assert!(other.state.stack.is_empty());
    start_step(&mut g, Step::End);
    assert_eq!(g.state.stack.len(), 1);
    let mut shrink = g.clone();
    shrink.state.players[0].mana[1] = 1;
    branch(&mut shrink, activation(servant, 1));
    pay(&mut shrink);
    settle(&mut shrink);
    assert_eq!(stats(&shrink, servant), (3, 4));
    assert!(shrink.on_battlefield(aura));
    assert_eq!(shrink.object_view(servant).controller, P);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Graveyard);
    assert_eq!(g.object_view(servant).controller, Q);
}

#[test]
fn water_servant_can_pump_below_zero_power_or_die_at_zero_toughness() {
    for ability in [0, 1] {
        let mut g = scenario(P);
        let servant = put(&mut g, P, "Water Servant", Battlefield);
        g.state.players[0].mana = [0, 4, 0, 0, 0, 0];
        for _ in 0..4 {
            act(&mut g, activation(servant, ability));
            pay(&mut g);
        }
        reject(&mut g, activation(servant, 1));
        settle(&mut g);
        if ability == 0 {
            assert_eq!(g.object_view(servant).zone, Graveyard);
        } else {
            assert_eq!(stats(&g, servant), (-1, 8));
            g.finish_cleanup();
            assert_eq!(stats(&g, servant), (3, 4));
        }
    }
}

#[test]
fn air_servant_needs_flight_at_both_checks_and_can_tap_itself_repeatedly() {
    let mut g = scenario(P);
    let servant = put(&mut g, P, "Air Servant", Battlefield);
    let lord = put(&mut g, Q, "Galerider Sliver", Battlefield);
    let sliver = put(&mut g, Q, "Sentinel Sliver", Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, servant), (4, 3));
    assert!(g.keywords(servant).contains(Keywords::FLYING));
    g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut g, activation(servant, 0));
    g.state.players[0].mana[5] = 2;
    act(&mut g, activation(servant, 0));
    reject(&mut g, target_card(bear));
    let mut self_tap = g.clone();
    for n in 0..2 {
        if n == 1 {
            self_tap.state.players[0].mana = [0, 1, 0, 0, 0, 2];
            act(&mut self_tap, activation(servant, 0));
        }
        aim(&mut self_tap, Target::Card(servant));
        pay_if_pending(&mut self_tap);
        settle(&mut self_tap);
        assert!(self_tap.object_view(servant).tapped);
        assert_eq!(self_tap.state.players[0].mana, [0; 6]);
    }
    aim(&mut g, Target::Card(sliver));
    pay(&mut g);
    let mut grounded = g.clone();
    grounded.move_object(lord, Graveyard);
    settle(&mut grounded);
    assert!(!grounded.object_view(sliver).tapped);
    settle(&mut g);
    assert!(g.object_view(sliver).tapped);
    assert!(!g.object_view(servant).tapped);
}
