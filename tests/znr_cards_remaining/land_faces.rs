use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn mana_action(game: &Game, card: CardId, color: usize) -> Action {
    let mut expected = [0; 6];
    expected[color] = 1;
    game.legal_actions()
        .into_iter()
        .find(|action| {
            matches!(action, Action::ActivateMana {
                card: source,
                production,
                ..
            } if *source == card && *production == expected)
        })
        .unwrap_or_else(|| panic!("missing mana ability for {}", game.object_view(card).name))
}

fn check_mana(game: &mut Game, player: Player, card: CardId, color: usize) {
    let mut expected = game.state.players[player.index()].mana;
    expected[color] += 1;
    let action = mana_action(game, card, color);
    act(game, action);
    assert_eq!(game.state.players[player.index()].mana, expected);
    assert!(game.object_view(card).tapped);
}

#[test]
fn every_znr_pathway_plays_either_untapped_face_and_taps_for_its_color() {
    let player = Player::P0;
    for (front, front_color, back, back_color) in [
        ("Branchloft Pathway", 4, "Boulderloft Pathway", 0),
        ("Brightclimb Pathway", 0, "Grimclimb Pathway", 2),
        ("Clearwater Pathway", 1, "Murkwater Pathway", 2),
        ("Cragcrown Pathway", 3, "Timbercrown Pathway", 4),
        ("Needleverge Pathway", 3, "Pillarverge Pathway", 0),
        ("Riverglide Pathway", 1, "Lavaglide Pathway", 3),
    ] {
        let mut root = scenario(player);
        root.state.players[player.index()].mana = [0; 6];
        let land = put(&mut root, player, front, Zone::Hand);
        let other_land = put(&mut root, player, "Forest", Zone::Hand);
        reject(&mut root, Action::AnnounceBack { card: land });
        for (name, color, action) in [
            (front, front_color, Action::PlayLand { card: land }),
            (back, back_color, Action::PlayLandBack { card: land }),
        ] {
            let mut raw = root.clone();
            let mut indexed = root.clone();
            let index = root
                .legal_actions()
                .iter()
                .position(|entry| *entry == action)
                .unwrap();
            indexed
                .apply_index(player, indexed.revision(), index)
                .unwrap();
            act(&mut raw, action);
            assert_eq!(indexed.snapshot(), raw.snapshot());
            let object = raw.object_view(land);
            assert_eq!((object.name, object.zone), (name, Zone::Battlefield));
            assert!(!object.tapped && !object.card.is_basic_land());
            let actions = raw.legal_actions();
            assert_eq!(
                actions
                    .iter()
                    .filter(|action| {
                        matches!(action, Action::ActivateMana { card, .. } if *card == land)
                    })
                    .count(),
                1
            );
            reject(&mut raw, Action::PlayLand { card: other_land });
            check_mana(&mut raw, player, land, color);
            raw.move_object(land, Zone::Hand);
            assert_eq!(raw.object_view(land).name, front);
        }
    }
}

#[test]
fn florahedron_and_fortification_offer_distinct_spell_and_tapped_land_routes() {
    let player = Player::P1;
    for (front, back) in [
        ("Tangled Florahedron", "Tangled Vale"),
        ("Vastwood Fortification", "Vastwood Thicket"),
    ] {
        let mut root = scenario(player);
        let id = put(&mut root, player, front, Zone::Hand);
        let opposing_creature = put(
            &mut root,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let mut land_game = root.clone();
        reject(&mut land_game, Action::PlayLand { card: id });
        act(&mut land_game, Action::PlayLandBack { card: id });
        let land = land_game.object_view(id);
        assert_eq!((land.name, land.zone), (back, Zone::Battlefield));
        assert!(land.tapped);
        assert!(
            !land_game.legal_actions().iter().any(|action| {
                matches!(action, Action::ActivateMana { card, .. } if *card == id)
            })
        );
        land_game.state.objects[id as usize].tapped = false;
        check_mana(&mut land_game, player, id, 4);

        if front == "Tangled Florahedron" {
            cast(&mut root, id, None);
            settle(&mut root);
            let creature = root.object_view(id);
            assert_eq!((creature.name, creature.zone), (front, Zone::Battlefield));
            assert!(creature.has_subtype("Elemental"));
            assert_eq!(stats(&root, id), (1, 1));
            assert!(!root.legal_actions().iter().any(|action| {
                matches!(action, Action::ActivateMana { card, .. } if *card == id)
            }));
            root.state.objects[id as usize].summoning_sick = false;
            check_mana(&mut root, player, id, 4);
        } else {
            cast(&mut root, id, Some(Target::Card(opposing_creature)));
            settle(&mut root);
            assert_eq!(root.object_view(id).zone, Zone::Graveyard);
            assert_eq!(root.object_view(opposing_creature).counters.plus_one, 1);
        }
    }
}
