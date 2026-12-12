//! Acceptance scenarios for the SNC gold, artifact, and land identities.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
}

fn mana_outputs(game: &Game, card: CardId) -> Vec<(usize, Action)> {
    let mut outputs: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| {
            let Action::ActivateMana {
                card: source,
                production,
                ..
            } = action
            else {
                return None;
            };
            if source != card {
                return None;
            }
            assert_eq!(production.iter().sum::<u32>(), 1);
            Some((
                production.iter().position(|amount| *amount == 1).unwrap(),
                action,
            ))
        })
        .collect();
    outputs.sort_by_key(|(color, _)| *color);
    outputs
}

#[test]
fn snc_basics_are_untapped_and_produce_one_exact_basic_mana() {
    let p = Player::P0;
    for (name, color) in [
        ("Plains", 0),
        ("Island", 1),
        ("Swamp", 2),
        ("Mountain", 3),
        ("Forest", 4),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert!(!game.object_view(land).tapped, "{name}");
        let [(output, action)] = mana_outputs(&game, land).try_into().unwrap();
        assert_eq!(output, color, "{name}");
        let mut expected = [8; 6];
        expected[color] += 1;
        act(&mut game, action);
        assert_eq!(game.state.players[p.index()].mana, expected, "{name}");
        assert!(game.object_view(land).tapped, "{name}");
    }
}

#[test]
fn snc_draw_lands_enter_tapped_then_offer_both_colors_or_the_paid_draw() {
    for p in [Player::P0, Player::P1] {
        for (name, colors) in [
            ("Botanical Plaza", [0, 4]),
            ("Racers' Ring", [3, 4]),
            ("Skybridge Towers", [0, 1]),
            ("Tramway Station", [2, 3]),
            ("Waterfront District", [1, 2]),
        ] {
            let mut game = scenario(p);
            let land = put(&mut game, p, name, Zone::Hand);
            act(&mut game, Action::PlayLand { card: land });
            assert!(game.object_view(land).tapped, "{name}");
            assert!(mana_outputs(&game, land).is_empty(), "{name}");
            game.state.objects[land as usize].tapped = false;
            let outputs = mana_outputs(&game, land);
            assert_eq!(
                outputs.iter().map(|(color, _)| *color).collect::<Vec<_>>(),
                colors,
                "{name}"
            );
            for (color, action) in outputs {
                let mut branch = game.clone();
                act(&mut branch, action);
                assert_eq!(branch.state.players[p.index()].mana[color], 9);
                assert!(branch.object_view(land).tapped);
            }
            game.state.players[p.index()].mana = [8; 6];
            game.state.players[p.index()].mana[colors[0]] = 0;
            reject(
                &mut game,
                Action::AnnounceActivate {
                    card: land,
                    ability: 1,
                    counter_payment: Counters::default(),
                },
            );
            game.state.players[p.index()].mana = [8; 6];
            activate(&mut game, land, 1);
            assert_eq!(game.object_view(land).zone, Zone::Graveyard, "{name}");
            settle(&mut game);
            assert_eq!(
                game.state.players[p.index()].cards_drawn_this_turn,
                1,
                "{name}"
            );
        }
    }
}

#[test]
fn snc_typed_trilands_offer_the_three_inherent_colors_and_cycle_for_three() {
    let p = Player::P0;
    for (name, colors) in [
        ("Jetmir's Garden", [0, 3, 4]),
        ("Raffine's Tower", [0, 1, 2]),
        ("Spara's Headquarters", [0, 1, 4]),
        ("Xander's Lounge", [1, 2, 3]),
        ("Ziatora's Proving Ground", [2, 3, 4]),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p, name, Zone::Hand);
        let mut cycle = game.clone();
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped, "{name}");
        assert!(mana_outputs(&game, land).is_empty(), "{name}");
        game.state.objects[land as usize].tapped = false;
        assert_eq!(
            mana_outputs(&game, land)
                .iter()
                .map(|(color, _)| *color)
                .collect::<Vec<_>>(),
            colors,
            "{name}"
        );
        cycle.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
        activate(&mut cycle, land, 0);
        assert_eq!(cycle.state.players[p.index()].mana, [0; 6]);
        assert_eq!(cycle.object_view(land).zone, Zone::Graveyard);
        settle(&mut cycle);
        assert_eq!(
            cycle.state.players[p.index()].cards_drawn_this_turn,
            1,
            "{name}"
        );
    }
}

#[test]
fn snc_search_lands_sacrifice_then_search_only_their_three_basic_types() {
    for p in [Player::P0, Player::P1] {
        for (name, types) in [
            ("Brokers Hideout", ["Forest", "Plains", "Island"]),
            ("Cabaretti Courtyard", ["Mountain", "Forest", "Plains"]),
            ("Maestros Theater", ["Island", "Swamp", "Mountain"]),
            ("Obscura Storefront", ["Plains", "Island", "Swamp"]),
            ("Riveteers Overlook", ["Swamp", "Mountain", "Forest"]),
        ] {
            let mut game = scenario(p);
            let fetch = put(&mut game, p, name, Zone::Hand);
            let basics = ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .map(|name| (name, put(&mut game, p, name, Zone::Library)));
            let tri = put(&mut game, p, "Jetmir's Garden", Zone::Library);
            let enemy = put(&mut game, p.other(), types[0], Zone::Library);
            act(&mut game, Action::PlayLand { card: fetch });
            assert!(!game.object_view(fetch).tapped, "{name}");
            pass_pair(&mut game);
            assert_eq!(game.object_view(fetch).zone, Zone::Graveyard, "{name}");
            assert_eq!(game.state.players[p.index()].life, 20);
            pass_pair(&mut game);
            assert!(game.observe(p).search_choice.is_some(), "{name}");
            assert!(game.observe(p.other()).search_choice.is_none());
            reject(&mut game, Action::ChooseSearch { card: tri });
            reject(&mut game, Action::ChooseSearch { card: enemy });
            for (basic, card) in basics {
                if types.contains(&basic) {
                    let mut branch = game.clone();
                    act(&mut branch, Action::ChooseSearch { card });
                    if branch.legal_actions().contains(&Action::FinishSearch) {
                        act(&mut branch, Action::FinishSearch);
                    }
                    assert!(branch.on_battlefield(card), "{name}: {basic}");
                    assert!(branch.object_view(card).tapped);
                    assert_eq!(branch.state.players[p.index()].life, 21);
                } else {
                    reject(&mut game, Action::ChooseSearch { card });
                }
            }
            act(&mut game, Action::FinishSearch);
            assert_eq!(game.state.players[p.index()].life, 21);
        }
    }
}
