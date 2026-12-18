//! Reprinted THB lands retain their original typed definitions.
use crate::iko_mana::assert_colors;
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P1;
const D: Player = Player::P0;

#[test]
fn the_five_basics_enter_untapped_and_have_their_intrinsic_mana_abilities() {
    for (color, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        branch(&mut g, Action::PlayLand { card });
        let land = g.object_view(card);
        assert!(!land.tapped);
        assert!(land.card.is_basic_land() && land.has_subtype(name));
        assert!(g.state.stack.is_empty());
        assert_colors(&mut g, card, &[color]);
    }
}

#[test]
fn each_temple_enters_tapped_scries_privately_and_offers_exactly_two_colors() {
    for (name, pair) in [
        ("Temple of Abandon", [3, 4]),
        ("Temple of Deceit", [1, 2]),
        ("Temple of Enlightenment", [0, 1]),
        ("Temple of Malice", [2, 3]),
        ("Temple of Plenty", [0, 4]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let top = put(&mut g, P, "Shock", Zone::Library);
        branch(&mut g, Action::PlayLand { card });
        assert!(g.object_view(card).tapped);
        assert_eq!(g.state.stack.len(), 1);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert!(g.observe(D).library_choice.is_none());
        let view = g.observe(P).library_choice.unwrap();
        assert_eq!(view.remaining.len(), 1);
        assert_eq!(view.remaining[0].id, top);
        let mut keep = g.clone();
        branch(
            &mut keep,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Top,
            },
        );
        settle(&mut keep);
        assert_eq!(keep.state.players[P.index()].library.last(), Some(&top));
        branch(
            &mut g,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].library.first(), Some(&top));
        assert!(g.object_view(card).tapped);
        assert_colors(&mut g, card, &pair);
    }
}

#[test]
fn field_of_ruin_sacrifices_for_an_opposing_nonbasic_and_both_searches_remain_private() {
    let mut g = scenario(P);
    let field = put(&mut g, P, "Field of Ruin", Zone::Hand);
    branch(&mut g, Action::PlayLand { card: field });
    assert!(!g.object_view(field).tapped);
    assert_colors(&mut g, field, &[5]);
    let own = put(&mut g, P, "Temple of Plenty", Zone::Battlefield);
    g.state.objects[own as usize].tapped = true;
    let basic = put(&mut g, D, "Plains", Zone::Battlefield);
    let victim = put(&mut g, D, "Temple of Malice", Zone::Battlefield);
    let my_land = put(&mut g, P, "Island", Zone::Library);
    let opponent_land = put(&mut g, D, "Mountain", Zone::Library);
    let wrong = put(&mut g, P, "Temple of Deceit", Zone::Library);
    let destroy = Action::AnnounceActivate {
        card: field,
        ability: 1,
        counter_payment: Counters::default(),
    };
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, destroy.clone());
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    branch(&mut g, destroy);
    for id in [field, own, basic] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(victim));
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.object_view(field).zone, Zone::Graveyard);
    let rng = g.state.rng;
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.state.rng, rng);
    for indestructible in [false, true] {
        let mut child = g.clone();
        if indestructible {
            child.grant_keyword_effects(
                &[victim],
                child.object_ref(victim),
                Keywords::INDESTRUCTIBLE,
            );
        }
        act(&mut child, Action::Pass);
        act(&mut child, Action::Pass);
        assert_eq!(child.on_battlefield(victim), indestructible);
        assert_eq!(child.actor(), Some(P));
        for card in [opponent_land, wrong] {
            reject(&mut child, Action::ChooseSearch { card });
        }
        branch(&mut child, Action::ChooseSearch { card: my_land });
        branch(&mut child, Action::FinishSearch);
        assert_eq!(child.actor(), Some(D));
        assert_eq!(child.object_view(my_land).zone, Zone::Library);
        assert_eq!(
            child
                .observe(D)
                .optional_search_sequence
                .unwrap()
                .simultaneous
                .unwrap(),
            [None; 2]
        );
        reject(&mut child, Action::ChooseSearch { card: my_land });
        branch(
            &mut child,
            Action::ChooseSearch {
                card: opponent_land,
            },
        );
        branch(&mut child, Action::FinishSearch);
        settle(&mut child);
        assert_ne!(child.state.rng, rng);
        for (card, player) in [(my_land, P), (opponent_land, D)] {
            let land = child.object_view(card);
            assert_eq!(land.zone, Zone::Battlefield);
            assert_eq!(land.controller, player);
            assert!(!land.tapped);
        }
    }
}
