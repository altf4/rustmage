use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn proliferate_poison(game: &mut Game, player: Player) {
    act(game, Action::ProliferatePlayer { player });
    act(game, Action::FinishProliferate);
    settle(game);
    assert_eq!(
        game.observe(player).players[player.index()].poison_counters,
        2
    );
}

#[test]
fn one_green_proliferate_sporesinger_chooses_growth_or_proliferate() {
    let p = Player::P0;
    for mode in [0, 1] {
        let mut game = scenario(p);
        let other = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut game, p, "Adaptive Sporesinger", Zone::Hand);
        game.state.players[p.other().index()].poison_counters = 1;
        cast(&mut game, source, None);
        passes(&mut game);
        act(&mut game, Action::ChooseMode { mode });
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::VIGILANCE)
        );
        if mode == 0 {
            target(&mut game, other);
            settle(&mut game);
            assert_eq!(stats(&game, other), (4, 4));
            assert!(
                game.object_view(other)
                    .keywords
                    .contains(Keywords::VIGILANCE)
            );
        } else {
            passes(&mut game);
            proliferate_poison(&mut game, p.other());
            assert_eq!(stats(&game, other), (2, 2));
        }
    }
}

#[test]
fn one_green_proliferate_cankerbloom_pays_sacrifice_for_each_mode() {
    let p = Player::P1;
    for (mode, target_name) in [(0, "Candy Trail"), (1, "Phyrexian Arena"), (2, "")] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Cankerbloom", Zone::Battlefield);
        let permanent =
            (mode != 2).then(|| put(&mut game, p.other(), target_name, Zone::Battlefield));
        game.state.players[p.other().index()].poison_counters = 1;
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(&mut game, Action::ChooseMode { mode });
        if let Some(card) = permanent {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(source),
                },
            );
            target(&mut game, card);
        }
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        pay(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        if let Some(card) = permanent {
            settle(&mut game);
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        } else {
            passes(&mut game);
            proliferate_poison(&mut game, p.other());
        }
    }
}

#[test]
fn one_green_proliferate_canopy_tests_live_flying_and_mana_value() {
    let p = Player::P0;
    for (victim, indestructible, proliferates) in [
        ("Candy Trail", true, true),
        ("Hedron Archive", false, false),
        ("Healer's Hawk", false, true),
    ] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Carnivorous Canopy", Zone::Hand);
        let victim = put(&mut game, p.other(), victim, Zone::Battlefield);
        if indestructible {
            game.grant_keyword_effects(
                &[victim],
                game.object_ref(victim),
                Keywords::INDESTRUCTIBLE,
            );
        }
        game.state.players[p.other().index()].poison_counters = 1;
        cast(&mut game, source, Some(Target::Card(victim)));
        passes(&mut game);
        assert_eq!(
            game.object_view(victim).zone,
            if indestructible {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        if proliferates {
            proliferate_poison(&mut game, p.other());
        } else {
            settle(&mut game);
            assert!(game.observe(p).proliferate_choice.is_none());
        }
    }
    let mut game = scenario(p);
    let source = put(&mut game, p, "Carnivorous Canopy", Zone::Hand);
    let grounded = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let _artifact = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: source });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(grounded),
        },
    );
}

#[test]
fn one_green_proliferate_vorrac_has_private_top_four_and_decline_branch() {
    let p = Player::P1;
    for takes_land in [false, true] {
        let mut game = scenario(p);
        let buried = game.top_library_card(p).unwrap();
        let known = ["Grizzly Bears", "Shock", "Llanowar Elves", "Forest"]
            .map(|name| put(&mut game, p, name, Zone::Library));
        let source = put(&mut game, p, "Contagious Vorrac", Zone::Hand);
        game.state.players[p.other().index()].poison_counters = 1;
        cast(&mut game, source, None);
        passes(&mut game);
        passes(&mut game);
        assert_eq!(
            game.observe(p).library_selection.unwrap().remaining.len(),
            4
        );
        assert!(game.observe(p.other()).library_selection.is_none());
        reject(&mut game, Action::SelectLibrary { card: known[0] });
        if takes_land {
            act(&mut game, Action::SelectLibrary { card: known[3] });
        }
        act(&mut game, Action::FinishLibrarySelection);
        assert_eq!(game.top_library_card(p), Some(buried));
        if takes_land {
            assert_eq!(game.object_view(known[3]).zone, Zone::Hand);
            assert!(game.observe(p).proliferate_choice.is_none());
        } else {
            proliferate_poison(&mut game, p.other());
            assert_eq!(game.object_view(known[3]).zone, Zone::Library);
        }
    }
}

#[test]
fn one_green_proliferate_longlegs_has_reach_and_pays_mana_and_sacrifice() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Copper Longlegs", Zone::Battlefield);
    assert!(game.object_view(source).keywords.contains(Keywords::REACH));
    game.state.players[p.other().index()].poison_counters = 1;
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut game, activate.clone());
    game.state.players[p.index()].mana[4] = 1;
    act(&mut game, activate);
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    passes(&mut game);
    proliferate_poison(&mut game, p.other());
}

#[test]
fn one_green_proliferate_roots_searches_only_basic_lands_or_proliferates() {
    let p = Player::P0;
    for mode in [0, 1] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Thirsting Roots", Zone::Hand);
        let nonbasic = put(&mut game, p, "Evolving Wilds", Zone::Library);
        let basic = put(&mut game, p, "Island", Zone::Library);
        game.state.players[p.other().index()].poison_counters = 1;
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseMode { mode });
        pay(&mut game);
        passes(&mut game);
        if mode == 0 {
            assert!(game.observe(p.other()).search_choice.is_none());
            reject(&mut game, Action::ChooseSearch { card: nonbasic });
            act(&mut game, Action::ChooseSearch { card: basic });
            if game.legal_actions().contains(&Action::FinishSearch) {
                act(&mut game, Action::FinishSearch);
            }
            assert_eq!(game.object_view(basic).zone, Zone::Hand);
        } else {
            proliferate_poison(&mut game, p.other());
        }
    }
}

#[test]
fn one_green_proliferate_restoration_targets_own_permanent_then_proliferates() {
    let p = Player::P1;
    for loses_target in [false, true] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Unnatural Restoration", Zone::Hand);
        let land = put(&mut game, p, "Forest", Zone::Graveyard);
        let other = put(&mut game, p.other(), "Forest", Zone::Graveyard);
        let instant = put(&mut game, p, "Shock", Zone::Graveyard);
        game.state.players[p.other().index()].poison_counters = 1;
        act(&mut game, Action::AnnounceCast { card: source });
        for card in [other, instant] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        target(&mut game, land);
        pay(&mut game);
        if loses_target {
            game.move_object(land, Zone::Exile);
            settle(&mut game);
            assert!(game.observe(p).proliferate_choice.is_none());
        } else {
            passes(&mut game);
            assert_eq!(game.object_view(land).zone, Zone::Hand);
            proliferate_poison(&mut game, p.other());
        }
    }
}
