//! Played checks for the eleven Dominaria identities that reuse canonical rules.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn dark_bargain_keeps_its_two_selected_cards_private() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Island", Zone::Library);
    let b = put(&mut g, P, "Mountain", Zone::Library);
    let c = put(&mut g, P, "Opt", Zone::Library);
    let spell = put(&mut g, P, "Dark Bargain", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.observe(P).library_selection.unwrap().remaining.len(), 3);
    assert!(g.observe(Q).library_selection.is_none());
    for card in [a, c] {
        act(&mut g, Action::SelectLibrary { card });
    }
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Hand);
    assert_eq!(g.object_view(c).zone, Zone::Hand);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].life, 18);
}

#[test]
fn deathbloom_thallid_and_feral_abomination_keep_their_canonical_death_rules() {
    let mut g = scenario(P);
    let feral = put(&mut g, P, "Feral Abomination", Zone::Battlefield);
    let foe = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let thallid = put(&mut g, Q, "Deathbloom Thallid", Zone::Battlefield);
    assert_eq!(stats(&g, feral), (5, 5));
    assert!(g.keywords(feral).contains(Keywords::DEATHTOUCH));
    let bite = put(&mut g, P, "Rabid Bite", Zone::Hand);
    announce(&mut g, bite, &[Target::Card(feral), Target::Card(foe)]);
    settle(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    let removal = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(thallid)));
    settle(&mut g);
    let token = g.controlled_token_ids(Q).next().unwrap();
    assert_eq!(stats(&g, token), (1, 1));
    assert!(g.has_subtype(token, "Saproling"));
}

#[test]
fn fire_elemental_and_yargle_keep_their_vanilla_bodies() {
    let mut g = scenario(P);
    for (name, size) in [
        ("Fire Elemental", (5, 4)),
        ("Yargle, Glutton of Urborg", (9, 3)),
    ] {
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(stats(&g, card), size);
        let definition = g.object_view(card).card;
        assert!(definition.activations().is_empty());
        assert!(definition.triggers().is_empty());
        assert_eq!(g.keywords(card), Keywords::NONE);
    }
}

#[test]
fn lavarunner_and_knight_use_their_live_graveyard_and_color_conditions() {
    let mut g = scenario(P);
    let runner = put(&mut g, P, "Ghitu Lavarunner", Zone::Battlefield);
    let knight = put(&mut g, Q, "Knight of Malice", Zone::Battlefield);
    let shock = put(&mut g, P, "Shock", Zone::Graveyard);
    put(&mut g, Q, "Opt", Zone::Graveyard);
    assert_eq!(stats(&g, runner), (1, 2));
    assert_eq!(stats(&g, knight), (2, 2));
    put(&mut g, P, "Opt", Zone::Graveyard);
    assert_eq!(stats(&g, runner), (2, 2));
    assert!(g.keywords(runner).contains(Keywords::HASTE));
    g.move_object(shock, Zone::Exile);
    assert_eq!(stats(&g, runner), (1, 2));
    put(&mut g, P, "Serra Angel", Zone::Battlefield);
    assert_eq!(stats(&g, knight), (3, 2));
    assert!(g.keywords(knight).contains(Keywords::FIRST_STRIKE));
    let white = put(&mut g, P, "Pacifism", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: white });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(knight),
        },
    );
}

#[test]
fn keldon_raider_and_soul_salvage_keep_their_choices_owned_and_exact() {
    let mut g = scenario(P);
    let choice = put(&mut g, P, "Mountain", Zone::Hand);
    let raider = put(&mut g, P, "Keldon Raider", Zone::Hand);
    let first = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let second = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    cast(&mut g, raider, None);
    passes(&mut g);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.state.players[P.index()].cards_drawn_this_turn, 0);
    act(&mut g, Action::Discard { card: choice });
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    let salvage = put(&mut g, P, "Soul Salvage", Zone::Hand);
    announce(&mut g, salvage, &[first, second].map(Target::Card));
    g.move_object(first, Zone::Exile);
    g.move_object(first, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
}

#[test]
fn radiating_lightning_and_run_amok_keep_their_canonical_recipient_filters() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let lightning = put(&mut g, P, "Radiating Lightning", Zone::Hand);
    cast(&mut g, lightning, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 17);
    assert_eq!(g.object_view(foe).damage, 1);
    assert_eq!(g.object_view(attacker).damage, 0);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    let amok = put(&mut g, P, "Run Amok", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: amok });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(idle),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (5, 5));
    assert!(g.keywords(attacker).contains(Keywords::TRAMPLE));
}
