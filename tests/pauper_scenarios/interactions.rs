use crate::flows::{announce_activation, apply_raw_and_index};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn take_inventory_counts_only_its_own_name_in_its_controllers_graveyard() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Frantic Inventory", Zone::Graveyard);
    put(&mut g, p.other(), "Take Inventory", Zone::Graveyard);
    put(&mut g, p, "Take Inventory", Zone::Exile);
    for total in [1, 3] {
        let card = put(&mut g, p, "Take Inventory", Zone::Hand);
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, total);
    }
}

#[test]
fn vehicles_animate_only_after_their_own_crew_threshold_is_paid() {
    let p = Player::P1;
    for (name, pilot, size, flying) in [
        ("Sky Skiff", "Elvish Mystic", (2, 3), true),
        ("Irontread Crusher", "Hill Giant", (6, 6), false),
    ] {
        let mut g = scenario(p);
        let vehicle = put(&mut g, p, name, Zone::Battlefield);
        let pilot = put(&mut g, p, pilot, Zone::Battlefield);
        assert!(!g.is_creature(vehicle));
        announce_activation(&mut g, vehicle, 0);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        reject(&mut g, Action::FinishCrew);
        let object = g.object_ref(pilot);
        act(&mut g, Action::ChooseCrewer { object });
        apply_raw_and_index(&mut g, Action::FinishCrew);
        settle(&mut g);
        assert!(g.object_view(pilot).tapped && g.is_creature(vehicle));
        assert_eq!(stats(&g, vehicle), size);
        assert_eq!(g.keywords(vehicle).contains(Keywords::FLYING), flying);
        g.finish_cleanup();
        assert!(!g.is_creature(vehicle));
    }
}

#[test]
fn attendant_and_scion_count_different_permanents_across_zones() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p.other(), "Hedron Crawler", Zone::Battlefield);
    let land = put(&mut g, p, "Tree of Tales", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    let attendant = put(&mut g, p, "Filigree Attendant", Zone::Hand);
    let scion = put(&mut g, p, "Scion of the Wild", Zone::Hand);
    assert_eq!(stats(&g, attendant), (1, 3));
    assert_eq!(stats(&g, scion), (0, 0));
    for card in [attendant, scion] {
        cast(&mut g, card, None);
        settle(&mut g);
    }
    assert_eq!(stats(&g, attendant), (2, 3));
    assert_eq!(stats(&g, scion), (2, 2));
    g.move_object(attendant, Zone::Graveyard);
    assert_eq!(stats(&g, attendant), (1, 3));
    assert_eq!(stats(&g, scion), (1, 1));
}

#[test]
fn kindred_spells_retain_their_subtypes_and_contribute_distinct_card_types() {
    let p = Player::P1;
    let mut g = scenario(p);
    let goyf = put(&mut g, p, "Tarmogoyf", Zone::Battlefield);
    let burn = put(&mut g, p, "Tarfire", Zone::Hand);
    cast(&mut g, burn, Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert!(g.has_subtype(burn, "Goblin"));
    assert_eq!(stats(&g, goyf), (2, 3)); // Kindred and instant.
    let aura = put(&mut g, p, "Bound in Silence", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(goyf)));
    settle(&mut g);
    assert!(g.has_subtype(aura, "Rebel") && g.has_subtype(aura, "Aura"));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(goyf)));
    let chant = put(&mut g, p, "Nature's Chant", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    act(&mut g, Action::AnnounceCast { card: chant });
    let cost = g.observe(p).cost_choices[0].index;
    act(&mut g, Action::ChooseSpellCost { cost });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(aura),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(stats(&g, goyf), (3, 4)); // Only enchantment is new.
}

#[test]
fn elvish_visionary_needs_green_then_draws_on_entry() {
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Elvish Visionary", Zone::Hand);
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceCast { card });
    g.state.players[p.index()].mana = [1, 0, 0, 0, 1, 0];
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn physical_raise_dead_and_the_osteomancers_copy_resolve_independently() {
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p, "Cheerful Osteomancer", Zone::Hand);
    let physical = put(&mut g, p, "Raise Dead", Zone::Hand);
    let first = put(&mut g, p, "Elvish Mystic", Zone::Graveyard);
    let second = put(&mut g, p, "Manakin", Zone::Graveyard);
    cast(&mut g, creature, None);
    settle(&mut g);
    let copy = g.observe(p).preparations[0].spell_copy.card;
    assert_ne!(g.object_view(physical).card, g.object_view(copy).card);
    cast(&mut g, physical, Some(Target::Card(first)));
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.object_view(physical).zone, Zone::Graveyard);
    assert!(g.object_view(creature).prepared);
    apply_raw_and_index(&mut g, Action::AnnounceExile { card: copy });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert!(!g.object_view(creature).prepared);
    assert_eq!(g.object_view(physical).zone, Zone::Graveyard);
}

#[test]
fn sign_in_blood_draws_and_charges_the_target_player() {
    let p = Player::P1;
    for target in [p, p.other()] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Sign in Blood", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(target)));
        settle(&mut game);
        let players = &game.state.players;
        assert_eq!(players[target.index()].life, 18);
        assert_eq!(players[target.index()].cards_drawn_this_turn, 2);
        assert_eq!(players[target.other().index()].life, 20);
        assert_eq!(players[target.other().index()].cards_drawn_this_turn, 0);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    }
}
