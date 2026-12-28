//! Mana production, land selection and counter-bearing permanents.
use super::permanents::{play, pool, produce};
use crate::flows::{announce_activation, apply_raw_and_index, checkpoint, start_step};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn star_compass_only_reflects_colors_of_its_controllers_basic_lands() {
    let mut g = scenario(P);
    let compass = play(&mut g, "Star Compass", None);
    assert!(g.object_view(compass).tapped);
    g.untap_active_player();
    put(&mut g, P, "Breeding Pool", Zone::Battlefield);
    put(&mut g, Q, "Swamp", Zone::Battlefield);
    put(&mut g, P, "Wastes", Zone::Battlefield);
    g.state.players[0].mana = [0; 6];
    for color in ["U", "G", "B", "C"] {
        reject(
            &mut g,
            Action::ActivateMana {
                card: compass,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: pool(color),
            },
        );
    }
    let mut blank = g.clone();
    produce(&mut blank, compass, [0; 6]);
    assert_eq!(blank.state.players[0].mana, [0; 6]);
    let basic = put(&mut g, P, "Mountain", Zone::Battlefield);
    g.state.objects[basic as usize].tapped = true;
    produce(&mut g, compass, pool("R"));
    assert_eq!(g.state.players[0].mana, pool("R"));
}
#[test]
fn guidance_counts_elves_on_both_sides_for_the_land_controller() {
    let mut g = scenario(P);
    let card = put(&mut g, Q, "Island", Zone::Battlefield);
    let aura = play(&mut g, "Elvish Guidance", Some(Target::Card(card)));
    g.state.players[0].mana = [0; 6];
    g.state.players[1].mana = [0; 6];
    act(&mut g, Action::Pass);
    let mut empty = g.clone();
    act(&mut empty, Action::TapMana { card });
    assert_eq!(empty.state.players[1].mana, pool("U"));
    for player in [P, Q] {
        put(&mut g, player, "Llanowar Elves", Zone::Battlefield);
        put(&mut g, player, "Llanowar Elves", Zone::Graveyard);
    }
    let mut removed = g.clone();
    removed.move_object(aura, Zone::Exile);
    act(&mut removed, Action::TapMana { card });
    assert_eq!(removed.state.players[1].mana, pool("U"));
    apply_raw_and_index(&mut g, Action::TapMana { card });
    assert_eq!(g.state.players[1].mana, pool("UGG"));
    assert_eq!(g.state.players[0].mana, [0; 6]);
}
#[test]
fn navigation_orb_puts_one_basic_or_gate_onto_the_battlefield_and_one_in_hand() {
    let mut g = scenario(P);
    let basic = put(&mut g, P, "Swamp", Zone::Library);
    let gate = put(&mut g, P, "Simic Guildgate", Zone::Library);
    let invalid = put(&mut g, P, "Breeding Pool", Zone::Library);
    let orb = play(&mut g, "Navigation Orb", None);
    announce_activation(&mut g, orb, 0);
    pay(&mut g);
    assert_eq!(g.object_view(orb).zone, Zone::Graveyard);
    checkpoint(&mut g, Action::ChooseSearch { card: gate });
    reject(&mut g, Action::ChooseSearch { card: invalid });
    for card in [basic, gate] {
        act(&mut g, Action::ChooseSearch { card });
    }
    act(&mut g, Action::FinishSearch);
    for (card, hand) in [(basic, gate), (gate, basic)] {
        let mut copy = g.clone();
        apply_raw_and_index(&mut copy, Action::ChooseSearchBattlefield { card });
        settle(&mut copy);
        assert!(copy.on_battlefield(card) && copy.object_view(card).tapped);
        assert_eq!(copy.object_view(hand).zone, Zone::Hand);
        assert_eq!(copy.object_view(invalid).zone, Zone::Library);
    }
}
#[test]
fn quiet_disrepair_chooses_destroy_or_life_only_on_your_upkeep() {
    for name in ["Manakin", "Glorious Anthem"] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, name, Zone::Battlefield);
        let aura = play(&mut g, "Quiet Disrepair", Some(Target::Card(unit)));
        g.state.active = Q;
        start_step(&mut g, Step::Upkeep);
        assert!(g.state.stack.is_empty());
        assert!(!g.legal_actions().contains(&Action::ChooseMode { mode: 0 }));
        g.state.active = P;
        start_step(&mut g, Step::Upkeep);
        for mode in [0, 1] {
            let mut branch = g.clone();
            apply_raw_and_index(&mut branch, Action::ChooseMode { mode });
            settle(&mut branch);
            assert_eq!(branch.on_battlefield(unit), mode == 1);
            assert_eq!(branch.on_battlefield(aura), mode == 1);
            assert_eq!(
                branch.state.players[0].life,
                if mode == 1 { 22 } else { 20 }
            );
        }
    }
}
#[test]
fn essence_flare_leaves_individual_toughness_counters_after_the_aura_departs() {
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let aura = play(&mut g, "Essence Flare", Some(Target::Card(unit)));
    start_step(&mut g, Step::Upkeep);
    settle(&mut g);
    assert_eq!(stats(&g, unit), (5, 3));
    g.state.active = Q;
    for count in 1..=2 {
        start_step(&mut g, Step::Upkeep);
        settle(&mut g);
        assert_eq!(g.counter_count(unit, CounterKind::ZeroMinusOne), count);
        assert_eq!(stats(&g, unit), (5, 3 - i128::from(count)));
    }
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&g, unit), (3, 1));
}
