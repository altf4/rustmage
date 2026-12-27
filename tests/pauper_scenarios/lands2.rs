//! Land abilities using private ordering and prevention.
use crate::flows::{announce_activation, apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn the_depths_order_three_cards_privately_before_tapping_for_blue() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Halimar Depths", Zone::Hand);
    let unseen = put(&mut g, P, "Bear Cub", Zone::Library);
    let cards = ["Island", "Mountain", "Swamp"].map(|n| put(&mut g, P, n, Zone::Library));
    g.state.players[0].mana = [0; 6];
    apply_raw_and_index(&mut g, Action::PlayLand { card });
    assert!(g.object_view(card).tapped);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.observe(P).library_selection.unwrap().remaining.len(), 3);
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: unseen });
    for card in cards {
        apply_raw_and_index(&mut g, Action::SelectLibrary { card });
    }
    act(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert!(
        g.state.players[0]
            .library
            .iter()
            .rev()
            .take(3)
            .copied()
            .eq(cards)
    );
    let activate = Action::ActivateMana {
        card,
        ability: 0,
        production: [0, 1, 0, 0, 0, 0],
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    reject(&mut g, activate.clone());
    g.untap_objects(&[card], untap_rules::UntapCause::Effect);
    apply_raw_and_index(&mut g, activate);
    assert_eq!(g.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
}

#[test]
fn oasis_taps_to_shield_a_creature_instead_of_producing_mana() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Oasis", Zone::Hand);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::PlayLand { card });
    assert!(!g.object_view(card).tapped);
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a,Action::ActivateMana{card:id,..}if *id==card))
    );
    announce_activation(&mut g, card, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_targets(&mut g, &[Target::Card(victim)]);
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(card).tapped);
    let burn = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, burn, Some(Target::Card(victim)));
    settle(&mut g);
    assert!(g.on_battlefield(victim));
    assert_eq!(g.object_view(victim).damage, 1);
}
