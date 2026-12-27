//! Actual Core Set 2019 green library selections and search consequences.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    pass_pair(game);
}

fn use_library_pick(game: &mut Game, card: CardId) {
    act(game, Action::SelectLibrary { card });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
}

fn finish_search(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(game, Action::FinishSearch);
    }
    settle(game);
}

#[test]
fn dryad_greenseeker_knows_its_top_card_and_reveals_only_a_land_it_takes() {
    let player = Player::P0;
    for (top_name, land) in [("Field of Ruin", true), ("Shock", false)] {
        let mut game = scenario(player);
        let seeker = put(&mut game, player, "Dryad Greenseeker", Zone::Battlefield);
        let top = put(&mut game, player, top_name, Zone::Library);
        activate(&mut game, seeker);
        assert!(game.object_view(seeker).tapped);
        assert!(game.observe(player.other()).library_selection.is_none());
        assert!(game.observe(player.other()).known_library_top[player.index()].is_none());
        if land {
            let view = game.observe(player).library_selection.unwrap();
            assert_eq!(view.candidates, [game.object_ref(top)]);
            let mut declined = game.clone();
            act(&mut declined, Action::FinishLibrarySelection);
            assert_eq!(
                declined.observe(player).known_library_top[player.index()]
                    .unwrap()
                    .object,
                game.object_ref(top)
            );
            assert!(declined.observe(player.other()).known_library_top[player.index()].is_none());
            use_library_pick(&mut game, top);
            settle(&mut game);
            assert_eq!(game.object_view(top).zone, Zone::Hand);
            assert!(
                game.observe(player.other())
                    .known_hand
                    .contains(&game.object_ref(top))
            );
        } else {
            let view = game.observe(player).library_selection.unwrap();
            assert!(view.candidates.is_empty());
            act(&mut game, Action::FinishLibrarySelection);
            settle(&mut game);
            assert_eq!(
                game.observe(player).known_library_top[player.index()]
                    .unwrap()
                    .object,
                game.object_ref(top)
            );
            assert_eq!(game.top_library_card(player), Some(top));
        }
    }
}

#[test]
fn elvish_clancaller_finds_only_its_exact_name_and_buffs_other_owned_elves() {
    let player = Player::P0;
    let mut game = scenario(player);
    let caller = put(&mut game, player, "Elvish Clancaller", Zone::Battlefield);
    let ally = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let opponent_elf = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let found = put(&mut game, player, "Elvish Clancaller", Zone::Library);
    let incorrect = put(&mut game, player, "Druid of the Cowl", Zone::Library);
    assert_eq!(stats(&game, caller), (1, 1));
    assert_eq!(stats(&game, ally), (2, 2));
    assert_eq!(stats(&game, opponent_elf), (1, 1));

    activate(&mut game, caller);
    assert!(game.object_view(caller).tapped);
    reject(&mut game, Action::ChooseSearch { card: incorrect });
    act(&mut game, Action::ChooseSearch { card: found });
    finish_search(&mut game);
    assert_eq!(game.object_view(found).zone, Zone::Battlefield);
    assert!(!game.object_view(found).tapped);
    assert_eq!(stats(&game, found), (2, 2));
    assert_eq!(stats(&game, caller), (2, 2));
    assert_eq!(stats(&game, ally), (3, 3));
}

#[test]
fn elvish_rejuvenator_looks_privately_and_puts_the_selected_land_in_tapped() {
    let player = Player::P0;
    let mut game = scenario(player);
    let rejuvenator = put(&mut game, player, "Elvish Rejuvenator", Zone::Hand);
    let land = put(&mut game, player, "Field of Ruin", Zone::Library);
    let nonland = put(&mut game, player, "Shock", Zone::Library);
    cast(&mut game, rejuvenator, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let choice = game.observe(player).library_selection.unwrap();
    assert_eq!(choice.remaining.len(), 5);
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: nonland });
    use_library_pick(&mut game, land);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(game.object_view(land).tapped);
    assert!(game.state.players[player.index()].library[..4].contains(&nonland));
}

#[test]
fn scapeshift_sacrifices_lands_on_resolution_then_searches_up_to_that_number() {
    let player = Player::P0;
    let mut game = scenario(player);
    let owned = ["Forest", "Mountain"].map(|name| put(&mut game, player, name, Zone::Battlefield));
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Plains", Zone::Battlefield);
    let found = put(&mut game, player, "Field of Ruin", Zone::Library);
    let nonland = put(&mut game, player, "Shock", Zone::Library);
    let spell = put(&mut game, player, "Scapeshift", Zone::Hand);
    cast(&mut game, spell, None);
    assert!(
        owned
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Battlefield)
    );
    pass_pair(&mut game);

    let mut zero = game.clone();
    let seed = zero.state.rng.0;
    act(&mut zero, Action::FinishEffectChoice);
    assert!(
        !zero
            .legal_actions()
            .contains(&Action::ChooseSearch { card: found })
    );
    finish_search(&mut zero);
    assert_ne!(zero.state.rng.0, seed);
    assert!(
        owned
            .iter()
            .all(|&card| zero.object_view(card).zone == Zone::Battlefield)
    );

    for card in [creature, foreign] {
        let object = game.object_ref(card);
        reject(&mut game, Action::Sacrifice { object });
    }
    for card in owned {
        let object = game.object_ref(card);
        act(&mut game, Action::Sacrifice { object });
    }
    act(&mut game, Action::FinishEffectChoice);
    assert!(
        owned
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Graveyard)
    );
    reject(&mut game, Action::ChooseSearch { card: nonland });
    act(&mut game, Action::ChooseSearch { card: found });
    finish_search(&mut game);
    assert_eq!(game.object_view(found).zone, Zone::Battlefield);
    assert!(game.object_view(found).tapped);
}

#[test]
fn skalla_wolf_can_reveal_a_multicolored_green_card_but_cannot_take_a_forest() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wolf = put(&mut game, player, "Skalla Wolf", Zone::Hand);
    let green = put(&mut game, player, "Savage Smash", Zone::Library);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    cast(&mut game, wolf, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: forest });
    use_library_pick(&mut game, green);
    settle(&mut game);
    assert_eq!(game.object_view(green).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(green))
    );
    assert!(game.state.players[player.index()].library[..4].contains(&forest));
}

#[test]
fn viviens_invocation_targets_only_after_the_entry_and_uses_departed_power() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let invocation = put(&mut game, player, "Vivien's Invocation", Zone::Hand);
    let direct_damage = put(&mut game, player, "Lightning Strike", Zone::Hand);
    let recipient = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let entrant = put(&mut game, player, "Hill Giant", Zone::Library);
    cast(&mut game, invocation, None);
    pass_pair(&mut game);
    assert!(game.observe(opponent).library_selection.is_none());

    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    assert_eq!(decline.object_view(entrant).zone, Zone::Library);
    assert_eq!(decline.object_view(recipient).zone, Zone::Battlefield);

    use_library_pick(&mut game, entrant);
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    cast(&mut game, direct_damage, Some(Target::Card(entrant)));
    settle(&mut game);
    assert_eq!(game.object_view(entrant).zone, Zone::Graveyard);
    assert_eq!(game.object_view(recipient).zone, Zone::Graveyard);
}
