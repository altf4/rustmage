use super::interoperability::{apply_observed, continue_decision, finish_resolution, take};
use crate::support::{put, scenario, spawn};
use rustmage_core::{cards::*, engine::*};

fn activate(game: &mut Game, card: CardId) {
    let view = game.observe(game.actor().unwrap());
    let at = view.actions.iter().position(|a| matches!(a, Action::AnnounceActivate { card: id, ability: 0, .. } if *id == card))
        .or_else(|| view.actions.iter().position(|a| matches!(a, Action::Activate { card: id, ability: 0, target: None, .. } if *id == card))).unwrap();
    apply_observed(game, &view, at);
}

#[test]
fn counted_mana_pays_a_sacrifice_and_only_valid_basic_lands_can_leave_the_hidden_library() {
    let p = Player::P0;
    let mut root = scenario(p);
    let druid = spawn(
        &mut root,
        p,
        Card::from_catalogue_id(8596),
        Zone::Battlefield,
    );
    let dryad = spawn(
        &mut root,
        p,
        Card::from_catalogue_id(8615),
        Zone::Battlefield,
    );
    let ally = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    root.state.objects[ally as usize].tapped = true;
    put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let ordinary = put(&mut root, p, "Forest", Zone::Library);
    let nonbasic = put(&mut root, p, "Breeding Pool", Zone::Library);
    let other_basic = put(&mut root, p, "Island", Zone::Library);
    root.state.players[p.index()].mana = [0; 6];
    let mana_action = |a: &Action| matches!(a, Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. } if *card == druid);
    let mut sick = root.clone();
    sick.state.objects[druid as usize].summoning_sick = true;
    assert!(!sick.observe(p).actions.iter().any(mana_action));
    let view = root.observe(p);
    let at = view.actions.iter().position(mana_action).unwrap();
    apply_observed(&mut root, &view, at);
    for _ in 0..6 {
        let view = root.observe(p);
        if view.players[p.index()].mana[4] != 0 {
            break;
        }
        continue_decision(&mut root, &view);
    }
    assert!(root.object_view(druid).tapped);
    assert_eq!(root.observe(p).players[p.index()].mana, [0, 0, 0, 0, 3, 0]);
    activate(&mut root, dryad);
    for _ in 0..12 {
        let view = root.observe(root.actor().unwrap());
        if view.search_choice.is_some() {
            break;
        }
        continue_decision(&mut root, &view);
    }
    let choice = root.observe(p);
    assert!(choice.search_choice.is_some());
    assert!(root.observe(p.other()).search_choice.is_none());
    assert_eq!(root.object_view(dryad).zone, Zone::Graveyard);
    assert_eq!(choice.players[p.index()].mana, [0, 0, 0, 0, 1, 0]);
    for card in [nonbasic, other_basic] {
        assert!(!choice.actions.contains(&Action::ChooseSearch { card }));
    }
    for selected in [false, true] {
        let mut branch = root.clone();
        if selected {
            take(&mut branch, Action::ChooseSearch { card: ordinary });
        }
        if branch.observe(p).actions.contains(&Action::FinishSearch) {
            take(&mut branch, Action::FinishSearch);
        }
        finish_resolution(&mut branch);
        let outcome = branch.object_view(ordinary);
        assert_eq!(
            outcome.zone,
            if selected {
                Zone::Battlefield
            } else {
                Zone::Library
            }
        );
        if selected {
            assert!(outcome.tapped);
        }
        assert_eq!(branch.object_view(nonbasic).zone, Zone::Library);
        assert_eq!(branch.object_view(other_basic).zone, Zone::Library);
    }
}

#[test]
fn optional_hand_land_choices_preserve_privacy_and_the_players_normal_land_play() {
    let p = Player::P1;
    for (id, draws) in [(8623, false), (8642, true)] {
        let mut root = scenario(p);
        let provider = spawn(&mut root, p, Card::from_catalogue_id(id), Zone::Battlefield);
        let site = put(
            &mut root,
            p,
            "Thornwood Falls",
            if draws { Zone::Library } else { Zone::Hand },
        );
        let normal = put(&mut root, p, "Forest", Zone::Hand);
        let private = put(&mut root, p, "Hill Giant", Zone::Hand);
        root.state.players[p.index()].mana = if draws { [0, 1, 0, 0, 1, 2] } else { [0; 6] };
        let mut sick = root.clone();
        sick.state.objects[provider as usize].summoning_sick = true;
        assert_eq!(sick.observe(p).actions.iter().any(|a| matches!(a, Action::Activate {card, ..} | Action::AnnounceActivate {card, ..} if *card == provider)), draws);
        activate(&mut root, provider);
        for _ in 0..12 {
            let view = root.observe(root.actor().unwrap());
            if view
                .actions
                .iter()
                .any(|a| matches!(a, Action::PutHandLand { object } if object.card == site))
            {
                break;
            }
            continue_decision(&mut root, &view);
        }
        let choice = root.observe(p);
        assert_eq!(
            choice.players[p.index()].cards_drawn_this_turn,
            u64::from(draws)
        );
        assert_eq!(root.object_view(provider).tapped, !draws);
        assert_eq!(choice.players[p.index()].mana, [0; 6]);
        assert!(choice.actions.contains(&Action::DeclineHandEntry));
        assert!(!choice.actions.contains(&Action::PutHandLand {
            object: root.object_ref(private)
        }));
        let hidden = root.observe(p.other());
        assert!(hidden.actions.is_empty());
        assert!(
            hidden
                .objects
                .iter()
                .all(|o| ![site, normal, private].contains(&o.id))
        );
        for select in [false, true] {
            let mut g = root.clone();
            let action = if select {
                Action::PutHandLand {
                    object: g.object_ref(site),
                }
            } else {
                Action::DeclineHandEntry
            };
            take(&mut g, action);
            finish_resolution(&mut g);
            assert_eq!(
                g.object_view(site).zone,
                if select {
                    Zone::Battlefield
                } else {
                    Zone::Hand
                }
            );
            if select {
                assert!(g.object_view(site).tapped);
            }
            assert_eq!(
                g.observe(p.other()).players[p.index()].life,
                20 + i128::from(select)
            );
            take(&mut g, Action::PlayLand { card: normal });
            assert_eq!(g.object_view(normal).zone, Zone::Battlefield);
        }
    }
}
