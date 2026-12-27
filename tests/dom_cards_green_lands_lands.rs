//! Dominaria check lands, Memorials, and distinct utility mana.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn tap_for(game: &mut Game, card: CardId, color: usize) {
    let mut expected = [0; 6];
    expected[color] = 1;
    game.state.players[P.index()].mana = [0; 6];
    choose(game, |action| {
        matches!(action, Action::ActivateMana { card: source, production, .. }
            if *source == card && *production == expected)
    });
    assert_eq!(game.state.players[P.index()].mana, expected);
    assert!(game.object_view(card).tapped);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn memorial(game: &mut Game, name: &str, mana_color: usize) -> CardId {
    let land = put(game, P, name, Zone::Hand);
    act(game, Action::PlayLand { card: land });
    assert!(game.object_view(land).tapped);
    game.untap_objects(&[land], untap_rules::UntapCause::Effect);
    tap_for(game, land, mana_color);
    game.untap_objects(&[land], untap_rules::UntapCause::Effect);
    game.state.players[P.index()].mana = [8; 6];
    land
}

fn begin_utility(game: &mut Game, land: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: land,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn checklands_require_a_controlled_land_with_either_live_subtype() {
    for (name, first, second, nonbasic, colors) in [
        (
            "Clifftop Retreat",
            "Mountain",
            "Plains",
            "Sacred Foundry",
            [3, 0],
        ),
        (
            "Hinterland Harbor",
            "Forest",
            "Island",
            "Breeding Pool",
            [4, 1],
        ),
        (
            "Isolated Chapel",
            "Plains",
            "Swamp",
            "Godless Shrine",
            [0, 2],
        ),
        ("Sulfur Falls", "Island", "Mountain", "Steam Vents", [1, 3]),
        (
            "Woodland Cemetery",
            "Swamp",
            "Forest",
            "Overgrown Tomb",
            [2, 4],
        ),
    ] {
        let mut board = scenario(P);
        put(&mut board, P.other(), first, Zone::Battlefield);
        put(&mut board, P, "Meandering River", Zone::Battlefield);
        let check = put(&mut board, P, name, Zone::Hand);
        let mut no_qualifier = board.clone();
        act(&mut no_qualifier, Action::PlayLand { card: check });
        assert!(no_qualifier.object_view(check).tapped, "{name}");

        for qualifier in [first, second, nonbasic] {
            let mut game = board.clone();
            put(&mut game, P, qualifier, Zone::Battlefield);
            act(&mut game, Action::PlayLand { card: check });
            assert!(!game.object_view(check).tapped, "{name} with {qualifier}");
            for color in colors {
                tap_for(&mut game.clone(), check, color);
            }
        }
    }
}

#[test]
fn cabal_stronghold_counts_basic_swamps_under_its_controllers_control() {
    let mut game = scenario(P);
    let stronghold = put(&mut game, P, "Cabal Stronghold", Zone::Hand);
    act(&mut game, Action::PlayLand { card: stronghold });
    assert!(!game.object_view(stronghold).tapped);
    tap_for(&mut game.clone(), stronghold, 5);

    let cost = [0, 0, 0, 0, 0, 3];
    let activate = |amount| Action::ActivateMana {
        card: stronghold,
        ability: 1,
        counter_payment: Counters::default(),
        payment: cost,
        production: [0, 0, amount, 0, 0, 0],
    };
    game.state.players[P.index()].mana = cost;
    let mut zero = game.clone();
    act(&mut zero, activate(0));
    assert_eq!(zero.state.players[P.index()].mana, [0; 6]);
    assert!(zero.object_view(stronghold).tapped);

    put(&mut game, P, "Swamp", Zone::Battlefield);
    put(&mut game, P, "Swamp", Zone::Battlefield);
    let borrowed = put(&mut game, P.other(), "Swamp", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed), P);
    put(&mut game, P.other(), "Swamp", Zone::Battlefield);
    put(&mut game, P, "Forest", Zone::Battlefield);
    put(&mut game, P, "Overgrown Tomb", Zone::Battlefield);
    reject(&mut game, activate(4));
    act(&mut game, activate(3));
    assert_eq!(game.state.players[P.index()].mana, [0, 0, 3, 0, 0, 0]);
    assert!(game.object_view(stronghold).tapped);
}

#[test]
fn cabal_stronghold_menu_shares_one_basic_swamp_count_across_paid_sources() {
    let cost = [0, 0, 0, 0, 0, 3];
    let black = [0, 0, 3, 0, 0, 0];
    for (providers, unrelated) in [(8, 96), (64, 256)] {
        let mut game = scenario(P);
        game.state.players[P.index()].mana = cost;
        for _ in 0..unrelated {
            put(&mut game, P, "Bear Cub", Zone::Battlefield);
        }
        let swamps = [
            put(&mut game, P, "Swamp", Zone::Battlefield),
            put(&mut game, P, "Swamp", Zone::Battlefield),
            put(&mut game, P.other(), "Swamp", Zone::Battlefield),
        ];
        game.change_controller(game.object_ref(swamps[2]), P);
        put(&mut game, P.other(), "Swamp", Zone::Battlefield);
        put(&mut game, P, "Overgrown Tomb", Zone::Battlefield);
        put(&mut game, P, "Forest", Zone::Battlefield);
        let sources: Vec<_> = (0..providers)
            .map(|_| put(&mut game, P, "Cabal Stronghold", Zone::Battlefield))
            .collect();

        Game::take_basic_land_count_rows();
        let menu = game.legal_actions();
        assert_eq!(
            Game::take_basic_land_count_rows(),
            game.state.objects.len(),
            "{providers} paid sources should share one walk"
        );
        for &source in &sources {
            assert!(menu.contains(&Action::ActivateMana {
                card: source,
                ability: 1,
                counter_payment: Counters::default(),
                payment: cost,
                production: black,
            }));
        }

        // Zero leaves the color/output selection open until the costs are paid.
        let source = sources[0];
        let deferred = Action::AnnounceMana {
            card: source,
            ability: 1,
            counter_payment: Counters::default(),
            production: [0; 6],
        };
        assert!(menu.contains(&deferred));
        let mut funded = game.clone();
        act(&mut funded, deferred.clone());
        pay(&mut funded);
        act(&mut funded, Action::ChooseMana { production: black });
        assert_eq!(funded.state.players[P.index()].mana, black);
        assert!(funded.object_view(source).tapped);

        for swamp in swamps {
            game.move_object(swamp, Zone::Graveyard);
        }
        act(&mut game, deferred);
        pay(&mut game);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(game.state.players[P.index()].mana, [0; 6]);
        assert!(game.object_view(source).tapped);
    }
}

#[test]
fn memorial_to_folly_returns_only_the_targeted_owned_creature() {
    let mut game = scenario(P);
    let land = memorial(&mut game, "Memorial to Folly", 2);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let rival = put(&mut game, P.other(), "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, P, "Shock", Zone::Graveyard);
    begin_utility(&mut game, land);
    reject(&mut game, target(rival));
    reject(&mut game, target(spell));
    act(&mut game, target(creature));
    finish_targets(&mut game);
    pay(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_view(rival).zone, Zone::Graveyard);
}

#[test]
fn memorials_to_genius_and_glory_draw_and_create_exact_results() {
    let mut genius = scenario(P);
    let blue = memorial(&mut genius, "Memorial to Genius", 1);
    let first = put(&mut genius, P, "Island", Zone::Library);
    let second = put(&mut genius, P, "Shock", Zone::Library);
    begin_utility(&mut genius, blue);
    pay(&mut genius);
    assert_eq!(genius.object_view(blue).zone, Zone::Graveyard);
    assert_eq!(genius.hand_count(P), 0);
    settle(&mut genius);
    assert_eq!(genius.hand_count(P), 2);
    for card in [first, second] {
        assert_eq!(genius.object_view(card).zone, Zone::Hand);
    }

    let mut glory = scenario(P);
    let white = memorial(&mut glory, "Memorial to Glory", 0);
    begin_utility(&mut glory, white);
    pay(&mut glory);
    assert_eq!(glory.object_view(white).zone, Zone::Graveyard);
    settle(&mut glory);
    let tokens: Vec<_> = glory.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        let view = glory.object_view(token);
        assert_eq!(view.card, Card::from_catalogue_id(5318));
        assert_eq!(view.colors, 1);
        assert_eq!((view.power, view.toughness), (1, 1));
        assert!(view.has_subtype("Soldier"));
    }
}

#[test]
fn memorial_to_unity_reveals_only_the_selected_creature() {
    let mut game = scenario(P);
    let land = memorial(&mut game, "Memorial to Unity", 4);
    let suffix = put(&mut game, P, "Island", Zone::Library);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Library);
    for name in ["Forest", "Mountain", "Plains"] {
        put(&mut game, P, name, Zone::Library);
    }
    let spell = put(&mut game, P, "Shock", Zone::Library);
    begin_utility(&mut game, land);
    pay(&mut game);
    pass_pair(&mut game);
    let view = game.observe(P).library_selection.unwrap();
    assert_eq!(view.remaining.len(), 5);
    assert!(!view.public && view.reveal);
    assert!(game.observe(P.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: spell });
    act(&mut game, Action::SelectLibrary { card: creature });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert!(
        game.observe(P.other())
            .known_hand
            .contains(&game.object_ref(creature))
    );
    assert_eq!(game.top_library_card(P), Some(suffix));
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
}

#[test]
fn memorial_to_war_can_target_itself_but_destroys_only_a_surviving_land() {
    let mut game = scenario(P);
    let land = memorial(&mut game, "Memorial to War", 3);
    let enemy = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    let creature = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    begin_utility(&mut game, land);
    reject(&mut game, target(creature));
    let mut self_target = game.clone();
    act(&mut self_target, target(land));
    finish_targets(&mut self_target);
    pay(&mut self_target);
    settle(&mut self_target);
    assert_eq!(self_target.object_view(land).zone, Zone::Graveyard);
    assert_eq!(self_target.object_view(enemy).zone, Zone::Battlefield);

    act(&mut game, target(enemy));
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
}

#[test]
fn zhalfirin_void_scries_privately_then_taps_for_colorless() {
    let mut game = scenario(P);
    let void = put(&mut game, P, "Zhalfirin Void", Zone::Hand);
    let next = put(&mut game, P, "Island", Zone::Library);
    let top = put(&mut game, P, "Shock", Zone::Library);
    act(&mut game, Action::PlayLand { card: void });
    assert!(!game.object_view(void).tapped);
    pass_pair(&mut game);
    assert_eq!(game.observe(P).library_choice.unwrap().remaining[0].id, top);
    assert!(game.observe(P.other()).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.top_library_card(P), Some(next));
    tap_for(&mut game, void, 5);
}

#[test]
fn dominaria_reprinted_lands_keep_their_canonical_mana_and_entry() {
    for (name, id, color) in [
        ("Plains", 0, 0),
        ("Island", 1, 1),
        ("Swamp", 2, 2),
        ("Mountain", 3, 3),
        ("Forest", 4, 4),
    ] {
        let mut game = scenario(P);
        let land = put(&mut game, P, name, Zone::Hand);
        assert_eq!(game.object_view(land).card, Card::from_catalogue_id(id));
        game.state.players[P.index()].mana = [0; 6];
        act(&mut game, Action::PlayLand { card: land });
        assert!(!game.object_view(land).tapped);
        act(&mut game, Action::TapMana { card: land });
        let mut expected = [0; 6];
        expected[color] = 1;
        assert_eq!(game.state.players[P.index()].mana, expected);
    }
    for (name, id, colors) in [
        ("Meandering River", 11867, [0, 1]),
        ("Timber Gorge", 11882, [3, 4]),
    ] {
        let mut game = scenario(P);
        let land = put(&mut game, P, name, Zone::Hand);
        assert_eq!(game.object_view(land).card, Card::from_catalogue_id(id));
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped);
        game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        for color in colors {
            tap_for(&mut game.clone(), land, color);
        }
    }
}
