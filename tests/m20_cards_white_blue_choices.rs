//! M20 search, timing, and targeted resolution choices.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

#[test]
fn battalion_can_decline_or_search_for_two_exact_names_and_reveal_them() {
    let player = Player::P1;
    let mut game = scenario(player);
    let on_hand = put(&mut game, player, "Battalion Foot Soldier", Zone::Hand);
    let first = put(&mut game, player, "Battalion Foot Soldier", Zone::Library);
    let second = put(&mut game, player, "Battalion Foot Soldier", Zone::Library);
    let other = put(&mut game, player, "Bear Cub", Zone::Library);
    let before = game.state.rng;
    cast(&mut game, on_hand, None);
    pass_pair(&mut game);
    pass_pair(&mut game);

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.state.rng, before);
    assert_eq!(declined.hand_count(player), 0);

    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: other });
    for card in [first, second] {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_ne!(game.state.rng, before);
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(
            game.observe(player.other())
                .known_hand
                .contains(&game.object_ref(card))
        );
    }
}

#[test]
fn goldmane_griffin_finds_ajani_in_the_chosen_zones() {
    let player = Player::P0;
    let mut game = scenario(player);
    let griffin = put(&mut game, player, "Goldmane Griffin", Zone::Hand);
    let graveyard = put(
        &mut game,
        player,
        "Ajani, Inspiring Leader",
        Zone::Graveyard,
    );
    let library = put(&mut game, player, "Ajani, Inspiring Leader", Zone::Library);
    let wrong = put(
        &mut game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Graveyard,
    );
    cast(&mut game, griffin, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(
        game.keywords(griffin)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let rng = game.state.rng;
    for (search_library, search_graveyard, card) in
        [(false, true, graveyard), (true, true, library)]
    {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseSearchZones {
                library: search_library,
                graveyard: search_graveyard,
            },
        );
        reject(&mut branch, Action::ChooseSearch { card: wrong });
        act(&mut branch, Action::ChooseSearch { card });
        if branch.legal_actions().contains(&Action::FinishSearch) {
            act(&mut branch, Action::FinishSearch);
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Hand);
        assert!(
            branch
                .observe(player.other())
                .known_hand
                .contains(&branch.object_ref(card))
        );
        assert_eq!(branch.state.rng != rng, search_library);
    }
}

#[test]
fn drawn_from_dreams_takes_two_from_private_seven_and_octoprophet_scries_two() {
    let player = Player::P1;
    let mut game = scenario(player);
    let dream = put(&mut game, player, "Drawn from Dreams", Zone::Hand);
    let library = game.state.players[player.index()].library.clone();
    let visible: Vec<_> = library.iter().rev().take(7).copied().collect();
    cast(&mut game, dream, None);
    pass_pair(&mut game);
    let selection = game.observe(player).library_selection.unwrap();
    assert_eq!(
        selection
            .remaining
            .iter()
            .map(|card| card.id)
            .collect::<Vec<_>>(),
        visible
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::FinishLibrarySelection);
    reject(&mut game, Action::SelectLibrary { card: library[0] });
    for card in [visible[1], visible[4]] {
        act(&mut game, Action::SelectLibrary { card });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert!(game.observe(player.other()).known_hand.is_empty());
    assert_eq!(game.hand_count(player), 2);
    assert_eq!(game.top_library_card(player), Some(library[0]));

    let octopus = put(&mut game, player, "Octoprophet", Zone::Hand);
    cast(&mut game, octopus, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let choice = game.observe(player).library_choice.unwrap();
    assert_eq!(choice.remaining.len(), 2);
    assert!(game.observe(player.other()).library_choice.is_none());
    let bottom = choice.remaining[0].id;
    let top = choice.remaining[1].id;
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: bottom,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.first(),
        Some(&bottom)
    );
    assert_eq!(game.top_library_card(player), Some(top));
}

#[test]
fn gods_willing_chooses_protection_before_scrying() {
    let player = Player::P1;
    let mut game = scenario(player);
    let blessing = put(&mut game, player, "Gods Willing", Zone::Hand);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: blessing });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    target(&mut game, own);
    pay(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(player).library_choice.is_none());
    act(&mut game, Action::ChooseKeyword { index: 3 });
    assert!(game.keywords(own).contains(Keywords::PROTECTION_RED));
    let card = game.observe(player).library_choice.unwrap().remaining[0].id;
    act(
        &mut game,
        Action::ArrangeLibrary {
            card,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.first(),
        Some(&card)
    );
}

#[test]
fn boreal_elemental_taxes_opposing_spells_with_its_binding() {
    let player = Player::P0;
    let mut game = scenario(player);
    let boreal = put(&mut game, player, "Boreal Elemental", Zone::Battlefield);
    let own = put(&mut game, player, "Unsummon", Zone::Hand);
    let opposing = put(&mut game, player.other(), "Unsummon", Zone::Hand);
    assert!(game.keywords(boreal).contains(Keywords::FLYING));
    let mut friendly = game.clone();
    act(&mut friendly, Action::AnnounceCast { card: own });
    target(&mut friendly, boreal);
    assert_eq!(friendly.mana_payment_domain().unwrap().generic, 0);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: opposing });
    target(&mut game, boreal);
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 2],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(boreal).zone, Zone::Hand);
}

#[test]
fn dungeon_geists_holds_the_opposing_creature_only_while_controlled() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let geists = put(&mut game, player, "Dungeon Geists", Zone::Hand);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let friendly = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast(&mut game, geists, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    target(&mut game, creature);
    let mut absent = game.clone();
    absent.move_object(geists, Zone::Graveyard);
    settle(&mut absent);
    assert!(absent.object_view(creature).tapped);
    absent.state.step = Step::End;
    pass_pair(&mut absent);
    assert!(!absent.object_view(creature).tapped);

    settle(&mut game);
    assert!(game.keywords(geists).contains(Keywords::FLYING));
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, opponent);
    assert!(game.object_view(creature).tapped);
}

#[test]
fn leyline_of_anticipation_lets_its_controller_cast_a_sorcery_during_opposing_upkeep() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let leyline = put(
        &mut game,
        player,
        "Leyline of Anticipation",
        Zone::Battlefield,
    );
    let sorcery = put(&mut game, player, "Divination", Zone::Hand);
    game.state.step = Step::Upkeep;
    act(&mut game, Action::Pass);
    let mut absent = game.clone();
    absent.move_object(leyline, Zone::Exile);
    reject(&mut absent, Action::AnnounceCast { card: sorcery });
    cast(&mut game, sorcery, None);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 2);
    assert_eq!(game.state.active, opponent);
}
