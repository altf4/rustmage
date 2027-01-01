use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn play(g: &mut Game, name: &str, target: Option<CardId>) {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, target.map(Target::Card));
}

fn expire(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.active, Q);
}

fn start(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn extinguish_spares_enchantment_creatures_but_feast_also_hits_an_enchanted_creature() {
    let mut g = scenario(P);
    let mine = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spirit = put(&mut g, Q, "Spirited Companion", Zone::Battlefield);
    let relic = put(&mut g, P, "Darksteel Ingot", Zone::Battlefield);
    let aura = put(&mut g, P, "Flight", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(enemy)));
    settle(&mut g);
    let mut wipe = g.clone();
    play(&mut wipe, "Extinguish All Hope", None);
    settle(&mut wipe);
    for id in [mine, enemy, aura] {
        assert_eq!(wipe.object_view(id).zone, Zone::Graveyard);
    }
    assert!(wipe.on_battlefield(spirit));
    assert!(wipe.on_battlefield(relic));

    let feast = put(&mut g, P, "Feast of Dreams", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: feast });
    reject(&mut g, target(mine));
    reject(&mut g, target(aura));
    act(&mut g, target(enemy));
    pay(&mut g);
    let mut rescued = g.clone();
    rescued.move_object(aura, Zone::Graveyard);
    settle(&mut rescued);
    assert!(rescued.on_battlefield(enemy));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn nightmarish_end_samples_hand_size_at_resolution_including_zero_then_expires() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Nightmarish End", Some(victim));
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(stats(&empty, victim), (3, 3));
    for _ in 0..2 {
        put(&mut g, P, "Forest", Zone::Hand);
    }
    put(&mut g, Q, "Forest", Zone::Hand);
    settle(&mut g);
    assert_eq!(stats(&g, victim), (1, 1));
    put(&mut g, P, "Swamp", Zone::Hand);
    assert_eq!(stats(&g, victim), (1, 1));
    expire(&mut g);
    assert_eq!(stats(&g, victim), (3, 3));
}

#[test]
fn ritual_samples_the_last_graveyard_size_for_a_black_zombie_without_the_cards_abilities() {
    let mut g = scenario(P);
    let goyf = put(&mut g, P, "Urborg Lhurgoyf", Zone::Graveyard);
    let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let land = put(&mut g, P, "Swamp", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    assert_eq!(stats(&g, goyf), (2, 3));
    let spell = put(&mut g, P, "Ritual of the Returned", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(land));
    reject(&mut g, target(enemy));
    act(&mut g, target(goyf));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(goyf, Zone::Hand);
    stale.move_object(goyf, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.controlled_token_ids(P).count(), 0);
    assert_eq!(stale.object_view(goyf).zone, Zone::Graveyard);
    let mut doubled = g.clone();
    put(&mut doubled, P, "Doubling Season", Zone::Battlefield);
    settle(&mut doubled);
    assert_eq!(doubled.controlled_token_ids(P).count(), 2);
    settle(&mut g);
    assert_eq!(g.object_view(goyf).zone, Zone::Exile);
    g.move_object(bear, Zone::Exile);
    let token = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    assert_eq!(stats(&g, token), (2, 3));
    let body = g.object_view(token);
    assert_eq!((body.kinds, body.colors), (CREATURE_KIND, colors::BLACK));
    assert!(!body.card.has_rules_abilities());
    assert!(g.has_subtype(token, "Zombie"));
    assert!(!g.has_subtype(token, "Lhurgoyf"));
}

#[test]
fn rollick_modifies_both_sides_once_and_leaves_later_creatures_alone() {
    let mut g = scenario(P);
    let weak = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let mine = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Rotted Hulk", Zone::Battlefield);
    play(&mut g, "Rollick of Abandon", None);
    settle(&mut g);
    assert_eq!(g.object_view(weak).zone, Zone::Graveyard);
    assert_eq!(stats(&g, mine), (5, 1));
    assert_eq!(stats(&g, enemy), (4, 3));
    let late = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&g, late), (2, 2));
    expire(&mut g);
    assert_eq!(stats(&g, mine), (3, 3));
    assert_eq!(stats(&g, enemy), (2, 5));
}

#[test]
fn spiteful_blow_needs_both_slots_but_can_destroy_one_legal_target_or_one_animated_land() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Spiteful Blow", Zone::Hand);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let land = put(&mut g, P, "Swamp", Zone::Battlefield);
    let mut same = g.clone();
    play(&mut same, "Elemental Uprising", Some(land));
    settle(&mut same);
    announce(&mut same, spell, &[Target::Card(land), Target::Card(land)]);
    settle(&mut same);
    assert_eq!(same.object_view(land).zone, Zone::Graveyard);
    assert!(same.on_battlefield(victim));

    announce(&mut g, spell, &[Target::Card(victim), Target::Card(land)]);
    let mut partial = g.clone();
    play(&mut partial, "Unsummon", Some(victim));
    settle(&mut partial);
    assert_eq!(partial.object_view(victim).zone, Zone::Hand);
    assert_eq!(partial.object_view(land).zone, Zone::Graveyard);
    settle(&mut g);
    for id in [victim, land] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn fonts_pay_sacrifice_before_resolving_even_with_no_return_targets_and_ire_can_hit_a_walker() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Font of Return", Zone::Battlefield);
    let corpse = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    act(&mut g, start(source));
    act(&mut g, Action::FinishTargets);
    pay(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(corpse).zone, Zone::Graveyard);

    let ire = put(&mut g, P, "Font of Ire", Zone::Battlefield);
    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    let creature = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    act(&mut g, start(ire));
    reject(&mut g, target(creature));
    act(&mut g, target(walker));
    pay(&mut g);
    assert_eq!(g.object_view(ire).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 6);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 1);
}

#[test]
fn magma_spray_exiles_a_creature_dying_for_any_reason_only_during_that_turn() {
    let mut g = scenario(P);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    play(&mut g, "Magma Spray", Some(bear));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    play(&mut g, "Magma Spray", Some(giant));
    settle(&mut g);
    assert_eq!(g.object_view(giant).damage, 2);
    let mut later = g.clone();
    play(&mut g, "Murder", Some(giant));
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Exile);
    expire(&mut later);
    assert_eq!(later.object_view(giant).damage, 0);
    later.state.players[P.index()].mana = [0, 0, 2, 0, 0, 1];
    let murder = put(&mut later, P, "Murder", Zone::Hand);
    act(&mut later, Action::Pass);
    cast(&mut later, murder, Some(Target::Card(giant)));
    settle(&mut later);
    assert_eq!(later.object_view(giant).zone, Zone::Graveyard);
}
