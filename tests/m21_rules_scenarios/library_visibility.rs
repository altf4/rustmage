use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CONTINUOUS_REVEAL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RevealLibraryTop],
    }],
    ..CardRules::EMPTY
};

fn empty_library(game: &mut Game, player: Player) {
    while let Some(top) = game.top_library_card(player) {
        game.move_object(top, Zone::Exile);
    }
}

fn known_top(game: &Game, viewer: Player, owner: Player) -> Option<ObjectRef> {
    game.observe(viewer).known_library_top[owner.index()].map(|card| card.object)
}

fn assert_face_only(game: &Game, viewer: Player, owner: Player, card: CardId) {
    let seen = game.observe(viewer).known_library_top[owner.index()].unwrap();
    assert_eq!(seen.object, RevealedLibraryCard::FACE_ONLY);
    assert_eq!(seen.card, game.object_view(card).card);
}

fn witness_top_then_remove_source(game: &mut Game, player: Player, top: CardId) {
    let opponent = player.other();
    let snoop = spawn(
        game,
        player,
        Card::from_name("Conspicuous Snoop").unwrap(),
        Zone::Battlefield,
    );
    assert_face_only(game, opponent, player, top);
    act(game, Action::Pass);
    let removal = put(game, opponent, "Shock", Zone::Hand);
    cast(game, removal, Some(Target::Card(snoop)));
    settle(game);
    assert_eq!(game.object_view(snoop).zone, Zone::Graveyard);
    assert_face_only(game, opponent, player, top);
}

#[test]
fn an_outside_hand_cast_moves_only_previously_witnessed_cards_into_public_hand_knowledge() {
    let player = Player::P0;
    let opponent = player.other();
    let snoop = Card::from_name("Conspicuous Snoop").unwrap();
    let _rules = fixture_rules::activate(&[(snoop, &CONTINUOUS_REVEAL)]);
    for witness in [false, true] {
        let mut game = scenario(player);
        let lier = put(
            &mut game,
            player,
            "Lier, Disciple of the Drowned",
            Zone::Battlefield,
        );
        assert!(game.on_battlefield(lier));
        let [deep, middle, top] = ["Island", "Mountain", "Plains"]
            .map(|name| put(&mut game, player, name, Zone::Library));
        if witness {
            witness_top_then_remove_source(&mut game, player, top);
        }
        let spell = put(&mut game, player, "See the Truth", Zone::Graveyard);
        let flashback = Action::AnnounceGrantedFlashback {
            card: spell,
            flash_surcharge: false,
        };
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == flashback)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, flashback.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, flashback);
        assert_eq!(game.snapshot(), indexed.snapshot());

        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        let view = game.observe(opponent);
        assert!(view.zone_reveals.is_empty());
        for card in [deep, middle, top] {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
            assert_eq!(
                view.known_hand.contains(&game.object_ref(card)),
                witness && card == top
            );
        }
    }
}

#[test]
fn a_forced_singleton_pick_keeps_its_witness_and_an_ordinary_private_choice_stays_hidden() {
    let player = Player::P0;
    let opponent = player.other();
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Conspicuous Snoop").unwrap(),
        &CONTINUOUS_REVEAL,
    )]);
    for forced in [false, true] {
        let mut game = scenario(player);
        empty_library(&mut game, player);
        let hidden = (!forced).then(|| put(&mut game, player, "Mountain", Zone::Library));
        let top = put(&mut game, player, "Island", Zone::Library);
        witness_top_then_remove_source(&mut game, player, top);
        let spell = put(&mut game, player, "See the Truth", Zone::Hand);
        cast(&mut game, spell, None);
        if !forced {
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert!(game.observe(opponent).library_selection.is_none());
            act(&mut game, Action::SelectLibrary { card: top });
            act(&mut game, Action::FinishLibrarySelection);
            if let Some(card) = hidden
                && game
                    .legal_actions()
                    .contains(&Action::OrderLibraryBottom { card })
            {
                act(&mut game, Action::OrderLibraryBottom { card });
            }
        }
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        assert_eq!(
            game.observe(opponent)
                .known_hand
                .contains(&game.object_ref(top)),
            forced
        );
        assert!(game.observe(opponent).zone_reveals.is_empty());
        if let Some(hidden) = hidden {
            assert_eq!(game.top_library_card(player), Some(hidden));
            assert_eq!(known_top(&game, opponent, player), None);
        }
    }
}

#[test]
fn transmogrify_keeps_exact_public_knowledge_when_only_a_revealed_card_remains() {
    let player = Player::P0;
    let owner = player.other();
    // Supply each library bottom first.
    for (names, prevented, revealed_count, known_name) in [
        (&["Bear Cub", "Island"][..], false, 2, Some("Island")),
        (&["Bear Cub"][..], true, 1, Some("Bear Cub")),
        (&["Island"][..], false, 1, Some("Island")),
        (&["Bear Cub", "Bear Cub"][..], false, 1, None),
        (&["Bear Cub", "Mountain", "Island"][..], false, 3, None),
    ] {
        let mut game = scenario(player);
        empty_library(&mut game, owner);
        let cards: Vec<_> = names
            .iter()
            .map(|name| put(&mut game, owner, name, Zone::Library))
            .collect();
        if prevented {
            put(&mut game, player, "Weathered Runestone", Zone::Battlefield);
        }
        let victim = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut game, player, "Transmogrify", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Exile);
        assert_eq!(game.observe(player).zone_reveals.len(), revealed_count);
        let observed = known_name.map(|name| {
            let position = names.iter().position(|printed| *printed == name).unwrap();
            game.object_ref(cards[position])
        });
        assert_eq!(known_top(&game, owner, owner), observed);
        if let Some(observed) = observed {
            assert_face_only(&game, player, owner, observed.card);
        } else {
            assert_eq!(known_top(&game, player, owner), None);
        }

        act(&mut game, Action::Pass);
        assert!(game.observe(player).zone_reveals.is_empty());
        assert_eq!(known_top(&game, owner, owner), observed);
        if let Some(observed) = observed {
            assert_face_only(&game, player, owner, observed.card);
        } else {
            assert_eq!(known_top(&game, player, owner), None);
        }
        let remaining = if prevented || names == ["Island"] {
            names.len()
        } else {
            names.len() - 1
        };
        assert_eq!(game.state.players[owner.index()].library.len(), remaining);
    }
}

#[test]
fn an_entry_choice_can_clear_the_reveal_journal_before_the_singleton_is_known() {
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(player);
    empty_library(&mut game, owner);
    let mimic = put(
        &mut game,
        owner,
        "Glasspool Mimic // Glasspool Shore",
        Zone::Library,
    );
    let island = put(&mut game, owner, "Island", Zone::Library);
    let victim = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let donor = put(&mut game, owner, "Roaming Throne", Zone::Battlefield);
    let spell = put(&mut game, player, "Transmogrify", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.observe(player).zone_reveals.len(), 2);

    let choice = Action::ChooseEntryCopy {
        object: Some(game.object_ref(donor)),
    };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(owner, indexed.revision(), index)
        .unwrap();
    act(&mut game, choice.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, choice);
    assert_eq!(game.snapshot(), indexed.snapshot());

    let choose_type = Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::from_name("Vampire").unwrap()),
    };
    assert!(game.legal_actions().contains(&choose_type));
    assert_eq!(game.object_view(mimic).zone, Zone::Library);
    assert!(game.observe(player).zone_reveals.is_empty());
    assert_eq!(
        known_top(&game, owner, owner),
        Some(game.object_ref(island))
    );
    assert_face_only(&game, player, owner, island);

    act(&mut game, choose_type);
    settle(&mut game);
    assert_eq!(game.object_view(mimic).zone, Zone::Battlefield);
    assert_eq!(stats(&game, mimic), (4, 4));
    assert!(game.has_subtype(mimic, "Vampire"));
    assert_eq!(
        known_top(&game, owner, owner),
        Some(game.object_ref(island))
    );
    assert_face_only(&game, player, owner, island);
}

#[test]
fn a_live_reveal_shows_each_separate_draw_and_only_the_original_top_of_a_batch() {
    let player = Player::P0;
    let opponent = player.other();
    let snoop = Card::from_name("Conspicuous Snoop").unwrap();
    let _rules = fixture_rules::activate(&[(snoop, &CONTINUOUS_REVEAL)]);
    let mut root = scenario(player);
    let [fourth, third, second, top] = ["Swamp", "Island", "Mountain", "Plains"]
        .map(|name| put(&mut root, player, name, Zone::Library));
    let provider = spawn(&mut root, player, snoop, Zone::Battlefield);
    put(
        &mut root,
        player,
        "Lier, Disciple of the Drowned",
        Zone::Battlefield,
    );
    assert_face_only(&root, opponent, player, top);

    for simultaneous in [false, true] {
        let mut game = root.clone();
        if simultaneous {
            let spell = put(&mut game, player, "See the Truth", Zone::Graveyard);
            act(
                &mut game,
                Action::AnnounceGrantedFlashback {
                    card: spell,
                    flash_surcharge: false,
                },
            );
            pay(&mut game);
        } else {
            let spell = put(&mut game, player, "Divination", Zone::Hand);
            cast(&mut game, spell, None);
        }
        act(&mut game, Action::Pass);
        let actor = game.actor().unwrap();
        let action = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        let snapshot = game.snapshot();
        let mut indexed = game.clone();
        indexed
            .apply_index(actor, indexed.revision(), action)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);

        let view = game.observe(opponent);
        for card in [top, second] {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
        }
        assert!(view.known_hand.contains(&game.object_ref(top)));
        assert_eq!(
            view.known_hand.contains(&game.object_ref(second)),
            !simultaneous
        );
        assert!(!view.known_hand.contains(&game.object_ref(third)));
        assert_eq!(
            game.object_view(third).zone,
            if simultaneous {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
        let next = if simultaneous { fourth } else { third };
        assert_face_only(&game, opponent, player, next);
        assert_eq!(game.object_view(provider).zone, Zone::Battlefield);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            if simultaneous { 0 } else { 2 }
        );
    }
}

#[test]
fn a_live_top_reveal_does_not_disclose_which_card_a_private_pick_took() {
    let player = Player::P0;
    let opponent = player.other();
    let snoop = Card::from_name("Conspicuous Snoop").unwrap();
    let _rules = fixture_rules::activate(&[(snoop, &CONTINUOUS_REVEAL)]);
    let mut root = scenario(player);
    let [fourth, third, second, top] = ["Swamp", "Island", "Mountain", "Plains"]
        .map(|name| put(&mut root, player, name, Zone::Library));
    spawn(&mut root, player, snoop, Zone::Battlefield);
    assert_face_only(&root, opponent, player, top);
    let spell = put(&mut root, player, "See the Truth", Zone::Hand);
    cast(&mut root, spell, None);
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    assert!(root.observe(opponent).library_selection.is_none());

    for (chosen, unchosen) in [(top, second), (second, top)] {
        let mut game = root.clone();
        let select = Action::SelectLibrary { card: chosen };
        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == select)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, select.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, select);
        for action in [
            Action::FinishLibrarySelection,
            Action::OrderLibraryBottom { card: unchosen },
            Action::OrderLibraryBottom { card: third },
        ] {
            let actor = game.actor().unwrap();
            let index = game
                .legal_actions()
                .iter()
                .position(|legal| *legal == action)
                .unwrap();
            indexed
                .apply_index(actor, indexed.revision(), index)
                .unwrap();
            act(&mut game, action);
            for card in [top, second, third] {
                assert!(
                    !game
                        .observe(opponent)
                        .known_hand
                        .contains(&game.object_ref(card))
                );
            }
            assert_eq!(game.snapshot(), indexed.snapshot());
        }
        settle(&mut game);
        assert_eq!(game.object_view(chosen).zone, Zone::Hand);
        assert_eq!(game.object_view(unchosen).zone, Zone::Library);
        assert_face_only(&game, opponent, player, fourth);
    }
}

#[test]
fn a_freshly_revealed_singleton_makes_only_the_previously_witnessed_pick_known() {
    let player = Player::P0;
    let opponent = player.other();
    let snoop = Card::from_name("Conspicuous Snoop").unwrap();
    let _rules = fixture_rules::activate(&[(snoop, &CONTINUOUS_REVEAL)]);
    for (lower_name, pick_top, live) in [
        ("Mountain", true, true),
        ("Mountain", false, true),
        ("Mountain", true, false),
        ("Plains", true, true),
        ("Plains", false, true),
    ] {
        let mut game = scenario(player);
        empty_library(&mut game, player);
        let lower = put(&mut game, player, lower_name, Zone::Library);
        let plains = put(&mut game, player, "Plains", Zone::Library);
        let provider = spawn(&mut game, player, snoop, Zone::Battlefield);
        let (chosen, remaining) = if pick_top {
            (plains, lower)
        } else {
            (lower, plains)
        };
        assert_face_only(&game, opponent, player, plains);
        if !live {
            act(&mut game, Action::Pass);
            let removal = put(&mut game, opponent, "Shock", Zone::Hand);
            cast(&mut game, removal, Some(Target::Card(provider)));
            settle(&mut game);
            assert_eq!(game.object_view(provider).zone, Zone::Graveyard);
            assert_face_only(&game, opponent, player, plains);
        }
        let spell = put(&mut game, player, "See the Truth", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.observe(opponent).library_selection.is_none());
        act(&mut game, Action::SelectLibrary { card: chosen });
        act(&mut game, Action::FinishLibrarySelection);
        let bottom = Action::OrderLibraryBottom { card: remaining };
        assert!(
            !game
                .observe(opponent)
                .known_hand
                .contains(&game.object_ref(chosen))
        );
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == bottom)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, bottom);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);

        assert_eq!(game.object_view(chosen).zone, Zone::Hand);
        assert_eq!(
            game.observe(opponent)
                .known_hand
                .contains(&game.object_ref(chosen)),
            live && pick_top && lower_name != "Plains",
        );
        if live {
            assert_face_only(&game, opponent, player, remaining);
            assert_eq!(
                known_top(&game, player, player),
                Some(game.object_ref(remaining))
            );
        } else {
            assert_eq!(known_top(&game, opponent, player), None);
        }
    }
}

#[test]
fn continuous_and_explicit_reveals_cannot_link_a_later_draw_to_either_private_pick() {
    let player = Player::P0;
    let opponent = player.other();
    let snoop = Card::from_name("Conspicuous Snoop").unwrap();
    let _rules = fixture_rules::activate(&[(snoop, &CONTINUOUS_REVEAL)]);
    let mut root = scenario(player);
    empty_library(&mut root, player);
    let lower = put(&mut root, player, "Shock", Zone::Library);
    let top = put(&mut root, player, "Shock", Zone::Library);
    assert_eq!(known_top(&root, opponent, player), None);
    let track = put(&mut root, player, "Track Down", Zone::Hand);
    cast(&mut root, track, None);
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    for card in [top, lower] {
        act(
            &mut root,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Top,
            },
        );
    }
    settle(&mut root);
    let before = root.observe(opponent).last_library_reveal.unwrap();
    assert_eq!(before.revealed.card, Card::Shock);
    assert_eq!(before.revealed.object, RevealedLibraryCard::FACE_ONLY);
    assert!(before.drawn.is_none());
    assert_eq!(
        root.observe(player)
            .last_library_reveal
            .unwrap()
            .revealed
            .object,
        root.object_ref(top)
    );

    assert_face_only(&root, opponent, player, top);
    assert_eq!(known_top(&root, player, player), Some(root.object_ref(top)));
    spawn(&mut root, player, snoop, Zone::Battlefield);
    let truth = put(&mut root, player, "See the Truth", Zone::Hand);
    cast(&mut root, truth, None);
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    let mut other_pick = None;
    for (chosen, unchosen) in [(top, lower), (lower, top)] {
        let mut game = root.clone();
        act(&mut game, Action::SelectLibrary { card: chosen });
        act(&mut game, Action::FinishLibrarySelection);
        let bottom = Action::OrderLibraryBottom { card: unchosen };
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == bottom)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, bottom);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);

        let view = game.observe(opponent);
        assert!(view.known_hand.is_empty());
        let serialized = serde_json::to_value(view).unwrap();
        if let Some(other) = &other_pick {
            assert_eq!(&serialized, other);
        } else {
            other_pick = Some(serialized);
        }
        assert_face_only(&game, opponent, player, unchosen);
        let mut authorized = game.clone();
        authorized.state.players[opponent.index()].opposing_library_top_play = true;
        assert_eq!(
            known_top(&authorized, opponent, player),
            Some(game.object_ref(unchosen))
        );

        assert_eq!(
            authorized
                .observe(opponent)
                .last_library_reveal
                .unwrap()
                .revealed
                .object,
            RevealedLibraryCard::FACE_ONLY
        );

        let draw = put(&mut game, player, "Revitalize", Zone::Hand);
        cast(&mut game, draw, None);
        settle(&mut game);
        assert_eq!(game.hand_count(player), 2);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        assert!(known_top(&game, opponent, player).is_none());
        let view = game.observe(opponent);
        assert_eq!(
            view.last_library_reveal.unwrap().revealed.object,
            RevealedLibraryCard::FACE_ONLY
        );
        assert_eq!(view.known_hand, [game.object_ref(unchosen)]);
        assert_eq!(
            view.objects
                .iter()
                .find(|object| object.id == unchosen)
                .unwrap()
                .card,
            Card::Shock
        );
        assert!(view.objects.iter().all(|object| object.id != chosen));
        game.state.players[opponent.index()].opposing_library_top_play = true;
        assert_eq!(
            game.observe(opponent)
                .last_library_reveal
                .unwrap()
                .revealed
                .object,
            RevealedLibraryCard::FACE_ONLY
        );
        assert_eq!(
            game.observe(opponent).known_hand,
            [game.object_ref(unchosen)]
        );
    }
}

#[test]
fn an_explore_reveal_keeps_the_reference_viewers_from_when_the_choice_opened() {
    let player = Player::P0;
    let opponent = player.other();
    let snoop = Card::from_name("Conspicuous Snoop").unwrap();
    let _rules = fixture_rules::activate(&[(snoop, &CONTINUOUS_REVEAL)]);
    for authorized_when_revealed in [false, true] {
        let mut game = scenario(player);
        let top = put(&mut game, player, "Shock", Zone::Library);
        let top = game.object_ref(top);
        spawn(&mut game, player, snoop, Zone::Battlefield);
        game.state.players[opponent.index()].opposing_library_top_play = authorized_when_revealed;
        let scout = put(&mut game, player, "Cenote Scout", Zone::Hand);
        cast(&mut game, scout, None);
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        let expected = if authorized_when_revealed {
            top
        } else {
            RevealedLibraryCard::FACE_ONLY
        };
        assert_eq!(
            game.observe(opponent)
                .explore_choice
                .unwrap()
                .revealed
                .object,
            expected
        );
        assert_eq!(
            game.observe(player).explore_choice.unwrap().revealed.object,
            top
        );

        game.state.players[opponent.index()].opposing_library_top_play = !authorized_when_revealed;
        assert_eq!(
            game.observe(opponent)
                .explore_choice
                .unwrap()
                .revealed
                .object,
            expected
        );
        assert_eq!(
            known_top(&game, opponent, player),
            Some(if authorized_when_revealed {
                RevealedLibraryCard::FACE_ONLY
            } else {
                top
            })
        );
        let keep = Action::ChooseExplore {
            object: top,
            graveyard: false,
        };
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == keep)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, keep);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        let history = game.observe(opponent).last_explore.unwrap();
        assert_eq!(history.revealed.unwrap().object, expected);
        assert_eq!(history.result, Some(expected));
    }
}
