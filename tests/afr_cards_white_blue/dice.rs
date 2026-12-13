use super::*;
use crate::support::{act, cast, choose, put, reject, settle};
use rustmage::{Card, Config, DeckRules, Keywords, LibraryDestination, Zone};

// Initial shuffles consume the same stream as gameplay. These seeds exercise
// both sides of each printed cutoff using only the consumer's public seed.
const BOUNDARIES: [(u64, u16); 4] = [(12, 9), (25, 10), (22, 19), (78, 20)];

fn seeded(seed: u64, p: Player) -> Game {
    let mut game = Game::new(Config {
        decks: [vec![Card::Island; 12], vec![Card::Island; 12]],
        seed,
        starting_player: p,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    for action in [
        Action::Keep,
        Action::Keep,
        Action::FinishOpeningHand,
        Action::FinishOpeningHand,
    ] {
        act(&mut game, action);
    }
    next_main(&mut game, p);
    game
}

fn float(game: &mut Game, p: Player, land: &str, count: usize) {
    for _ in 0..count {
        let card = put(game, p, land, Zone::Battlefield);
        act(game, Action::TapMana { card });
    }
}

fn roll(game: &mut Game, p: Player) -> u16 {
    for _ in 0..12 {
        if let Some(event) = game.observe(p).last_dice_roll {
            assert_eq!(event.player, p);
            assert_eq!((event.sides, event.modifier, event.kept.len()), (20, 0, 1));
            assert_eq!(game.observe(p.other()).last_dice_roll, Some(event.clone()));
            return event.kept[0];
        }
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("the spell or ability did not roll");
}

fn scry_bottom(game: &mut Game, p: Player, count: usize) -> Vec<CardId> {
    let cards: Vec<_> = game
        .observe(p)
        .library_choice
        .unwrap()
        .remaining
        .into_iter()
        .map(|o| o.id)
        .collect();
    assert_eq!(cards.len(), count);
    assert!(game.observe(p.other()).library_choice.is_none());
    for &card in &cards {
        act(
            game,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Bottom,
            },
        );
    }
    cards
}

#[test]
fn contact_other_plane_resolves_its_private_scry_before_the_public_draw_count_changes() {
    let p = Player::P1;
    for (seed, expected) in BOUNDARIES {
        let mut game = seeded(seed, p);
        float(&mut game, p, "Island", 4);
        let spell = put(&mut game, p, "Contact Other Plane", Zone::Hand);
        cast(&mut game, spell, None);
        let before = game.observe(p).players[p.index()].cards_drawn_this_turn;
        assert_eq!(roll(&mut game, p), expected);
        let (look, draws) = match expected {
            1..=9 => (0, 2),
            10..=19 => (2, 2),
            _ => (3, 3),
        };
        let bottom = if look > 0 {
            assert_eq!(
                game.observe(p).players[p.index()].cards_drawn_this_turn,
                before
            );
            scry_bottom(&mut game, p, look)
        } else {
            Vec::new()
        };
        settle(&mut game);
        let view = game.observe(p);
        assert_eq!(
            view.players[p.index()].cards_drawn_this_turn,
            before + draws
        );
        assert_eq!(visible(&game, p, spell).zone, Zone::Graveyard);
        for id in bottom {
            // A five-card library scrying three and drawing three reaches one
            // of the cards sent to the bottom. The earlier cases cannot.
            if look < 3 {
                assert!(
                    view.objects
                        .iter()
                        .all(|o| o.id != id || o.zone != Zone::Hand)
                );
            }
        }
    }
}

#[test]
fn guides_ignore_the_lowest_dice_and_one_trickster_trigger_follows_windseers_scry() {
    let p = Player::P0;
    for (guides, expected_without_replacements) in [(0, Some(9)), (1, None), (2, None)] {
        let mut game = seeded(12, p);
        float(&mut game, p, "Island", 4);
        let source = put(&mut game, p, "Djinni Windseer", Zone::Hand);
        put(&mut game, p, "Feywild Trickster", Zone::Battlefield);
        // Opposing replacement effects do not add dice to this player's roll.
        put(&mut game, p.other(), "Pixie Guide", Zone::Battlefield);
        for _ in 0..guides {
            let guide = put(&mut game, p, "Pixie Guide", Zone::Battlefield);
            assert!(visible(&game, p, guide).keywords.contains(Keywords::FLYING));
        }
        cast(&mut game, source, None);
        let face = roll(&mut game, p);
        if let Some(expected) = expected_without_replacements {
            assert_eq!(face, expected);
        }
        let event = game.observe(p).last_dice_roll.unwrap();
        assert_eq!(event.ignored.len(), guides);
        assert!(event.ignored.iter().all(|&ignored| ignored <= face));
        let count = match face {
            1..=9 => 1,
            10..=19 => 2,
            _ => 3,
        };
        assert!(game.observe(p).objects.iter().all(|o| o.token.is_none()));
        scry_bottom(&mut game, p, count);
        settle(&mut game);
        let view = game.observe(p);
        let tokens: Vec<_> = view
            .objects
            .iter()
            .filter(|o| o.token.is_some() && o.zone == Zone::Battlefield)
            .collect();
        assert_eq!(tokens.len(), 1);
        let token = tokens[0];
        assert_eq!(token.controller, p);
        assert_eq!(token.card, Card::from_catalogue_id(8682));
        assert_eq!((token.power, token.toughness), (1, 1));
        assert!(token.keywords.contains(Keywords::FLYING));
        assert!(
            visible(&game, p, source)
                .keywords
                .contains(Keywords::FLYING)
        );
        assert_eq!(view.last_dice_roll.unwrap().sequence, 1);
    }
}

#[test]
fn sorcerer_targets_only_its_own_spell_cards_and_its_low_result_is_optional() {
    let p = Player::P0;
    for (seed, expected) in &BOUNDARIES[..2] {
        let mut game = seeded(*seed, p);
        float(&mut game, p, "Island", 5);
        let spell = put(&mut game, p, "Shock", Zone::Graveyard);
        let creature = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
        let other = put(&mut game, p.other(), "Shock", Zone::Graveyard);
        let source = put(&mut game, p, "Aberrant Mind Sorcerer", Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        reject(&mut game, target(creature));
        reject(&mut game, target(other));
        act(&mut game, target(spell));
        assert_eq!(roll(&mut game, p), *expected);
        if *expected < 10 {
            let mut decline = game.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            settle(&mut decline);
            assert_eq!(visible(&decline, p, spell).zone, Zone::Graveyard);
            act(&mut game, Action::ChooseOptional { accept: true });
            settle(&mut game);
            next_main(&mut game, p.other());
            next_main(&mut game, p);
        } else {
            settle(&mut game);
        }
        assert_eq!(visible(&game, p, spell).zone, Zone::Hand);
        assert_eq!(visible(&game, p, other).zone, Zone::Graveyard);
    }
}

#[test]
fn persuasion_routes_the_zone_choice_to_the_owner_of_a_stolen_creature() {
    let p = Player::P1;
    for (seed, expected) in BOUNDARIES {
        let mut game = seeded(seed, p.other());
        float(&mut game, p.other(), "Island", 5);
        let stolen = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let controller = put(&mut game, p.other(), "Mind Flayer", Zone::Hand);
        cast(&mut game, controller, None);
        pass_pair(&mut game);
        act(&mut game, target(stolen));
        settle(&mut game);
        assert_eq!(visible(&game, p, stolen).controller, p.other());
        next_main(&mut game, p);
        float(&mut game, p, "Island", 3);
        let friendly = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut game, p, "Power of Persuasion", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(&mut game, target(friendly));
        act(&mut game, target(stolen));
        finish_announcement(&mut game);
        assert_eq!(roll(&mut game, p), expected);
        match expected {
            1..=9 => {
                settle(&mut game);
                assert_eq!(visible(&game, p, stolen).zone, Zone::Hand);
            }
            10..=19 => {
                assert_eq!(game.actor(), Some(p));
                let exact = visible(&game, p, stolen).reference;
                let mut bottom = game.clone();
                act(
                    &mut bottom,
                    Action::ChooseLibraryDestination {
                        object: exact,
                        destination: LibraryDestination::Bottom,
                    },
                );
                act(
                    &mut game,
                    Action::ChooseLibraryDestination {
                        object: exact,
                        destination: LibraryDestination::Top,
                    },
                );
                for (branch, is_top) in [(&mut game, true), (&mut bottom, false)] {
                    settle(branch);
                    next_main(branch, p.other());
                    next_main(branch, p);
                    let drawn = branch
                        .observe(p)
                        .objects
                        .iter()
                        .any(|o| o.id == stolen && o.zone == Zone::Hand);
                    assert_eq!(drawn, is_top);
                }
            }
            20 => {
                settle(&mut game);
                assert_eq!(visible(&game, p, stolen).controller, p);
                next_main(&mut game, p.other());
                next_main(&mut game, p);
                assert_eq!(visible(&game, p, stolen).controller, p);
                next_main(&mut game, p.other());
                assert_eq!(visible(&game, p, stolen).controller, p.other());
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn scions_flash_entry_checks_its_target_before_rolling_and_only_high_results_skip_an_untap() {
    let p = Player::P0;
    for (seed, expected) in &BOUNDARIES[..2] {
        let mut game = seeded(*seed, p.other());
        let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, p, "Scion of Stygia", Zone::Hand);
        let response = put(&mut game, p, "Unsummon", Zone::Hand);
        act(&mut game, Action::Pass);
        float(&mut game, p, "Island", 4);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        reject(&mut game, target(source));
        act(&mut game, target(victim));
        let mut invalid = game.clone();
        if invalid.actor() != Some(p) {
            act(&mut invalid, Action::Pass);
        }
        cast(&mut invalid, response, Some(Target::Card(victim)));
        settle(&mut invalid);
        assert!(invalid.observe(p).last_dice_roll.is_none());
        assert_eq!(roll(&mut game, p), *expected);
        settle(&mut game);
        assert!(visible(&game, p, victim).tapped);
        next_main(&mut game, p);
        next_main(&mut game, p.other());
        assert_eq!(visible(&game, p, victim).tapped, *expected >= 10);
        next_main(&mut game, p);
        next_main(&mut game, p.other());
        assert!(!visible(&game, p, victim).tapped);
    }
}

#[test]
fn investigator_hides_its_three_card_choice_and_moving_one_to_hand_does_not_draw() {
    let p = Player::P0;
    for (seed, expected) in &BOUNDARIES[..2] {
        let mut game = seeded(*seed, p);
        float(&mut game, p, "Island", 6);
        let source = put(&mut game, p, "Arcane Investigator", Zone::Battlefield);
        act(&mut game, activate(source, 0));
        finish_announcement(&mut game);
        let before = game.observe(p).players[p.index()].clone();
        assert_eq!(roll(&mut game, p), *expected);
        if *expected >= 10 {
            let choice = game.observe(p).library_selection.unwrap();
            assert!(game.observe(p.other()).library_selection.is_none());
            assert_eq!(
                (choice.minimum, choice.maximum, choice.remaining.len()),
                (1, 1, 3)
            );
            reject(&mut game, Action::FinishLibrarySelection);
            let chosen = choice.remaining[1].id;
            let selection = Action::SelectLibrary { card: chosen };
            let snapshot = game.snapshot();
            let mut indexed = game.clone();
            let at = game
                .legal_actions()
                .iter()
                .position(|a| *a == selection)
                .unwrap();
            act(&mut game, selection);
            indexed.apply_index(p, indexed.revision(), at).unwrap();
            assert_eq!(game.snapshot(), indexed.snapshot());
            indexed.restore(&snapshot).unwrap();
            assert!(indexed.legal_actions().contains(&Action::SelectLibrary {
                card: choice.remaining[0].id
            }));
            for _ in 0..6 {
                if game.observe(p).library_selection.is_none() {
                    break;
                }
                choose(&mut game, |a| {
                    matches!(
                        a,
                        Action::OrderLibraryBottom { .. } | Action::FinishLibrarySelection
                    )
                });
            }
            settle(&mut game);
            assert_eq!(visible(&game, p, chosen).zone, Zone::Hand);
        } else {
            settle(&mut game);
        }
        let after = &game.observe(p).players[p.index()];
        assert_eq!(after.hand_count, before.hand_count + 1);
        assert_eq!(
            after.cards_drawn_this_turn - before.cards_drawn_this_turn,
            u64::from(*expected < 10)
        );
    }
}

#[test]
fn spellbook_copies_only_the_exiled_spell_and_charges_the_price_of_the_actual_roll() {
    let p = Player::P1;
    for (seed, expected) in BOUNDARIES {
        let mut game = seeded(seed, p);
        float(&mut game, p, "Island", 2);
        float(&mut game, p, "Mountain", 1);
        let source = put(&mut game, p, "Wizard's Spellbook", Zone::Battlefield);
        let original = put(&mut game, p.other(), "Lightning Strike", Zone::Graveyard);
        let bystander = put(&mut game, p, "Lightning Strike", Zone::Graveyard);
        let creature = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
        let mut off_timing = game.clone();
        let interrupt = put(&mut off_timing, p, "Shock", Zone::Hand);
        cast(&mut off_timing, interrupt, Some(Target::Player(p.other())));
        reject(&mut off_timing, activate(source, 0));
        act(&mut game, activate(source, 0));
        reject(&mut game, target(creature));
        act(&mut game, target(original));
        finish_announcement(&mut game);
        assert!(visible(&game, p, source).tapped);
        assert_eq!(roll(&mut game, p), expected);
        assert_eq!(visible(&game, p, original).zone, Zone::Exile);
        let actions = game.legal_actions();
        let copies: Vec<_> = actions
            .into_iter()
            .filter(|a| matches!(a, Action::CastExiledDuringResolution { .. }))
            .collect();
        assert_eq!(copies.len(), 1);
        let foreign = visible(&game, p, original).reference;
        reject(
            &mut game,
            Action::CastExiledDuringResolution {
                object: foreign,
                face: rustmage::CastFace::Normal,
            },
        );
        let mut decline = game.clone();
        act(&mut decline, Action::FinishResolutionCasts);
        settle(&mut decline);
        assert_eq!(decline.observe(p).players[p.other().index()].life, 20);
        let before = game.observe(p).players[p.index()].mana.iter().sum::<u32>();
        act(&mut game, copies[0].clone());
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        finish_announcement(&mut game);
        let cost = match expected {
            1..=9 => 2,
            10..=19 => 1,
            _ => 0,
        };
        let after = game.observe(p).players[p.index()].mana.iter().sum::<u32>();
        assert_eq!(before - after, cost);
        if game
            .legal_actions()
            .contains(&Action::FinishResolutionCasts)
        {
            act(&mut game, Action::FinishResolutionCasts);
        }
        settle(&mut game);
        assert_eq!(game.observe(p).players[p.other().index()].life, 17);
        assert_eq!(visible(&game, p, original).zone, Zone::Exile);
        assert_eq!(visible(&game, p, bystander).zone, Zone::Graveyard);
    }
}
