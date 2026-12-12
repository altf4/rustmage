use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// MID 200,201,210
#[test]
fn festival_window_and_infusion_offer_only_matching_cards_and_move_the_remainder() {
    let p = Player::P1;
    for (name, payment, pick, dest, other, look) in [
        (
            "Storm the Festival",
            [0, 0, 0, 0, 3, 7],
            "Hill Giant",
            Zone::Battlefield,
            "Murder",
            5,
        ),
        (
            "Tapping at the Window",
            [0, 0, 0, 0, 1, 2],
            "Bear Cub",
            Zone::Hand,
            "Murder",
            3,
        ),
        (
            "Arcane Infusion",
            [0, 1, 0, 1, 0, 3],
            "Murder",
            Zone::Hand,
            "Bear Cub",
            4,
        ),
    ] {
        let mut g = scenario(p);
        let selected = put(&mut g, p, pick, Zone::Library);
        let mut rest = Vec::new();
        for _ in 1..look {
            rest.push(put(&mut g, p, other, Zone::Library));
        }
        let spell = put(&mut g, p, name, Zone::Graveyard);
        flashback(&mut g, spell, &[], payment);
        resolve_one(&mut g);
        assert!(g.observe(p.other()).library_selection.is_none());
        reject(&mut g, Action::SelectLibrary { card: rest[0] });
        let mut declined = g.clone();
        act(&mut declined, Action::FinishLibrarySelection);
        finish(&mut declined);
        assert_eq!(
            declined.object_view(selected).zone,
            if name == "Tapping at the Window" {
                Zone::Graveyard
            } else {
                Zone::Library
            }
        );
        act(&mut g, Action::SelectLibrary { card: selected });
        if_legal(&mut g, Action::FinishLibrarySelection);
        finish(&mut g);
        assert_eq!(g.object_view(selected).zone, dest);
        for id in rest {
            if name == "Tapping at the Window" {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            } else {
                assert!(
                    g.state.players[p.index()]
                        .library
                        .iter()
                        .take(look - 1)
                        .any(|x| *x == id)
                );
            }
        }
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
    }
}

// MID 191,241
#[test]
fn path_fetches_tapped_and_insight_keeps_a_private_play_permission_on_the_opponents_card() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Forest", Zone::Battlefield);
    put(&mut g, p, "Island", Zone::Battlefield);
    let plains = put(&mut g, p, "Plains", Zone::Library);
    let path = put(&mut g, p, "Path to the Festival", Zone::Graveyard);
    flashback(&mut g, path, &[], [0, 0, 0, 0, 1, 4]);
    select(&mut g, Action::ChooseSearch { card: plains });
    if_legal(&mut g, Action::FinishSearch);
    assert!(g.on_battlefield(plains));
    assert!(g.object_view(plains).tapped);
    assert_ne!(g.state.pending, Pending::Priority);
    choose(&mut g, |action| {
        matches!(
            action,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    });
    finish(&mut g);
    let land = put(&mut g, p.other(), "Mountain", Zone::Library);
    let rival = put(&mut g, p.other(), "Shock", Zone::Library);
    let insight = put(&mut g, p, "Siphon Insight", Zone::Graveyard);
    act(&mut g, Action::AnnounceFlashback { card: insight });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 1, 0, 0, 1],
        },
    );
    resolve_one(&mut g);
    assert!(g.observe(p.other()).library_selection.is_none());
    let decision = g.snapshot();
    let select_land = Action::SelectLibrary { card: land };
    let index = g
        .legal_actions()
        .iter()
        .position(|a| a == &select_land)
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, select_land);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&decision).unwrap();
    act(&mut indexed, Action::SelectLibrary { card: rival });
    if_legal(&mut indexed, Action::FinishLibrarySelection);
    finish(&mut indexed);
    assert_eq!(indexed.object_view(rival).zone, Zone::Exile);
    if_legal(&mut g, Action::FinishLibrarySelection);
    finish(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    assert!(
        !g.observe(p.other())
            .objects
            .iter()
            .any(|obj| obj.id == land)
    );
    assert!(
        g.observe(p)
            .exile_permissions
            .iter()
            .any(|permission| permission.object == g.object_ref(land)
                && permission.spend_any_mana
                && permission.expiry == ExilePlayExpiry::WhileExiled)
    );
    assert!(
        g.state.players[p.other().index()]
            .library
            .iter()
            .next()
            .is_some_and(|id| *id == rival)
    );
    choose(
        &mut g,
        |a| matches!(a,Action::PlayLand{card,..} if *card==land),
    );
    assert_eq!(g.object_view(land).controller, p);
    assert_eq!(g.object_view(land).owner, p.other());
}
