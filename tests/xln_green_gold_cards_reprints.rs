//! Canonical definitions adopted by Ixalan through their existing Oracle identities.
use super::*;

#[test]
fn old_ixalan_explorers_keep_their_independent_bodies_and_feed_the_walker() {
    let player = Player::P0;
    for (name, printed) in [
        ("Ixalli's Diviner", (0, 3)),
        ("Tishana's Wayfinder", (2, 2)),
    ] {
        let mut game = scenario(player);
        let walker = cast_named(&mut game, player, "Wildgrowth Walker", None);
        settle(&mut game);
        let nonland = put(&mut game, player, "Bear Cub", Zone::Library);
        let explorer = cast_named(&mut game, player, name, None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        let reveal = game.observe(player).explore_choice.unwrap().revealed;
        assert_eq!(reveal.object, game.object_ref(nonland));
        act(
            &mut game,
            Action::ChooseExplore {
                object: reveal.object,
                graveyard: false,
            },
        );
        settle(&mut game);
        assert_eq!(game.top_library_card(player), Some(nonland));
        assert_eq!(stats(&game, explorer), (printed.0 + 1, printed.1 + 1));
        assert_eq!(stats(&game, walker), (2, 4));
        assert_eq!(game.state.players[player.index()].life, 23);
    }
}

#[test]
fn brontodon_reuses_its_abilityless_body_and_crash_grants_temporary_trample() {
    let player = Player::P0;
    let mut game = scenario(player);
    let big = cast_named(&mut game, player, "Ancient Brontodon", None);
    settle(&mut game);
    let view = game.object_view(big);
    assert_eq!(view.card, Card::from_catalogue_id(13096));
    assert!(!view.card.has_rules_abilities());
    assert_eq!((view.power, view.toughness), (9, 9));
    cast_named(
        &mut game,
        player,
        "Crash the Ramparts",
        Some(Target::Card(big)),
    );
    settle(&mut game);
    assert_eq!(stats(&game, big), (12, 12));
    assert!(game.keywords(big).contains(Keywords::TRAMPLE));

    let turn = game.state.turn;
    for _ in 0..32 {
        if game.state.turn != turn {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_ne!(game.state.turn, turn);
    assert_eq!(stats(&game, big), (9, 9));
    assert!(!game.keywords(big).contains(Keywords::TRAMPLE));
}

#[test]
fn canonical_itlimoc_transforms_in_place_after_regisaur_and_its_token_enter() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Jungle Delver", Zone::Battlefield);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let chosen = put(&mut game, player, "Ancient Brontodon", Zone::Library);
    let rites = cast_named(&mut game, player, "Growing Rites of Itlimoc", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let selected = game.observe(player).library_selection.unwrap();
    assert_eq!(selected.remaining.len(), 4);
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: chosen });
    for _ in 0..6 {
        if game.state.pending == Pending::Priority {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::FinishLibrarySelection | Action::OrderLibraryBottom { .. }
            )
        });
    }
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(chosen))
    );

    cast_named(&mut game, player, "Regisaur Alpha", None);
    settle(&mut game);
    let exact_front = game.object_ref(rites);
    advance_to(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_ref(rites), exact_front);
    let back = game.object_view(rites);
    assert_eq!(back.card, Card::from_catalogue_id(5585));
    assert_eq!(back.name, "Itlimoc, Cradle of the Sun");
    game.state.players[player.index()].mana = [0; 6];
    let mana = |ability, production| Action::ActivateMana {
        card: rites,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    };
    let mut one = game.clone();
    act(&mut one, mana(0, [0, 0, 0, 0, 1, 0]));
    assert_eq!(one.state.players[player.index()].mana[4], 1);
    act(&mut game, mana(1, [0, 0, 0, 0, 4, 0]));
    assert_eq!(game.state.players[player.index()].mana[4], 4);
}

#[test]
fn call_to_the_feast_reuses_three_white_lifelink_vampires_and_they_can_gain_life() {
    let player = Player::P0;
    let mut game = scenario(player);
    cast_named(&mut game, player, "Call to the Feast", None);
    settle(&mut game);
    let tokens: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|row| row.zone == Zone::Battlefield && row.is_token())
        .collect();
    assert_eq!(tokens.len(), 3);
    for token in &tokens {
        assert_eq!(token.card, Card::from_catalogue_id(5575));
        assert_eq!(token.controller, player);
        assert_eq!(token.colors, 1 << ChoiceColor::White.index());
        assert_eq!((token.power, token.toughness), (1, 1));
        assert!(token.has_subtype("Vampire"));
        assert!(token.keywords.contains(Keywords::LIFELINK));
        game.state.objects[token.id as usize].summoning_sick = false;
    }
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_to(&mut game, Step::Attackers);
    for token in tokens {
        act(&mut game, Action::Attack { card: token.id });
    }
    act(&mut game, Action::FinishAttackers);
    advance_to(&mut game, Step::Main2);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.state.players[player.other().index()].life, 17);
}
