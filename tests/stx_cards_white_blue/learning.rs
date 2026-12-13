use super::*;
use rustmage::{Config, DeckRules, OutsideGameConfig, OutsideGameMode};

fn with_lesson(p: Player) -> Game {
    let mut pools = [vec![], vec![]];
    pools[p.index()] = vec![
        Card::Shock,
        Card::from_name("Environmental Sciences").unwrap(),
    ];
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 60], vec![Card::Forest; 60]],
            seed: 81,
            starting_player: p,
            deck_rules: DeckRules::Constructed,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::ConstructedSideboard,
            pools,
        },
    )
    .unwrap();
    let mut game = scenario(p);
    game.state.outside_game = configured.state.outside_game;
    game
}

fn learn(game: &mut Game, p: Player) {
    reach(game, &Action::DeclineOutsideCards);
    assert_eq!(game.actor(), Some(p));
    assert!(
        game.observe(p.other())
            .outside_choice
            .unwrap()
            .pool
            .is_none()
    );
    reject(game, Action::ChooseOutsideCard { index: 0 });
}

#[test]
fn the_spell_effect_precedes_learning_and_the_revealed_lesson_is_public() {
    let p = Player::P0;
    for name in [
        "Guiding Voice",
        "Arcane Subtraction",
        "Study Break",
        "Hunt for Specimens",
        "Pop Quiz",
    ] {
        let mut game = with_lesson(p);
        let bear = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, p.other(), "Swamp", Zone::Library);
        let next = put(&mut game, p, "Mountain", Zone::Library);
        let top = put(&mut game, p, "Island", Zone::Library);
        let spell = put(&mut game, p, name, Zone::Hand);
        match name {
            "Guiding Voice" | "Arcane Subtraction" => {
                cast(&mut game, spell, Some(Target::Card(bear)))
            }
            "Study Break" => {
                act(&mut game, Action::AnnounceCast { card: spell });
                act(&mut game, Action::FinishTargets);
                pay(&mut game);
            }
            _ => cast(&mut game, spell, None),
        }
        learn(&mut game, p);
        let before_reveal = game.observe(p);
        match name {
            "Guiding Voice" => assert_eq!(
                visible(&game, p, bear).counters.get(CounterKind::PlusOne),
                1
            ),
            "Arcane Subtraction" => assert_eq!(
                (
                    visible(&game, p, bear).power,
                    visible(&game, p, bear).toughness
                ),
                (-2, 2)
            ),
            "Study Break" => assert!(!visible(&game, p, bear).tapped),
            "Hunt for Specimens" => {
                let pest = before_reveal.objects.iter().find(|o| o.is_token()).unwrap();
                assert_eq!(
                    (pest.card, pest.controller),
                    (Card::from_catalogue_id(8985), p)
                );
                assert_eq!((pest.colors, pest.power, pest.toughness), (20, 1, 1));
            }
            "Pop Quiz" => {
                assert_eq!(visible(&game, p, top).zone, Zone::Hand);
                let mut rummage = game.clone();
                act(&mut rummage, Action::Discard { card: top });
                settle(&mut rummage);
                assert_eq!(visible(&rummage, p, top).zone, Zone::Graveyard);
                assert_eq!(visible(&rummage, p, next).zone, Zone::Hand);
                assert!(
                    rummage
                        .observe(p.other())
                        .objects
                        .iter()
                        .all(|o| o.id != next)
                );
            }
            _ => unreachable!(),
        }
        act(&mut game, Action::ChooseOutsideCard { index: 1 });
        settle(&mut game);
        let public = game.observe(p.other());
        let learned = public
            .objects
            .iter()
            .find(|o| o.card == Card::from_catalogue_id(8696) && o.zone == Zone::Hand)
            .unwrap();
        assert_eq!(learned.owner, p);
        assert!(public.known_hand.contains(&learned.reference));
        assert_eq!(public.sideboard_counts.unwrap()[p.index()], 1);
        assert!(game.observe(p).objects.iter().all(|o| o.id != second));
    }
}

#[test]
fn a_surviving_study_break_target_preserves_learn_and_an_entirely_illegal_plan_stops_it() {
    let p = Player::P1;
    for (name, two) in [
        ("Guiding Voice", false),
        ("Arcane Subtraction", false),
        ("Study Break", false),
        ("Study Break", true),
    ] {
        let mut game = with_lesson(p);
        let a = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let b = put(&mut game, p.other(), "Goblin Piker", Zone::Battlefield);
        let spell = put(&mut game, p, name, Zone::Hand);
        let response = put(&mut game, p, "Unsummon", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, target(a));
        if two {
            act(&mut game, target(b));
        }
        finish_targets(&mut game);
        cast(&mut game, response, Some(Target::Card(a)));
        if two {
            learn(&mut game, p);
            assert!(visible(&game, p, b).tapped);
            act(&mut game, Action::DeclineOutsideCards);
        }
        settle(&mut game);
        assert_eq!(visible(&game, p, a).zone, Zone::Hand);
        assert_eq!(game.observe(p).sideboard_counts.unwrap()[p.index()], 2);
    }
}

#[test]
fn divide_by_zero_returns_positive_mana_value_permanents_and_spells_to_their_owners() {
    let p = Player::P0;
    for stack in [false, true] {
        let mut game = with_lesson(p);
        let artifact = put(&mut game, p.other(), "Mox Jasper", Zone::Battlefield);
        let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
        let spell = put(&mut game, p, "Divide by Zero", Zone::Hand);
        let victim = if stack {
            let id = put(&mut game, p.other(), "Shock", Zone::Hand);
            act(&mut game, Action::Pass);
            cast(&mut game, id, Some(Target::Player(p)));
            act(&mut game, Action::Pass);
            id
        } else {
            put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield)
        };
        act(&mut game, Action::AnnounceCast { card: spell });
        for zero in [artifact, land] {
            reject(&mut game, target(zero));
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: if stack {
                    Target::Spell(victim)
                } else {
                    Target::Card(victim)
                },
            },
        );
        finish_targets(&mut game);
        learn(&mut game, p);
        assert_eq!(visible(&game, p.other(), victim).zone, Zone::Hand);
        act(&mut game, Action::DeclineOutsideCards);
        settle(&mut game);
        assert_eq!(game.observe(p).players[p.index()].life, 20);
    }
}

#[test]
fn entry_learn_equipment_and_the_single_attack_trigger_have_separate_outcomes() {
    let p = Player::P1;
    for name in ["Professor of Symbology", "Poet's Quill", "Sparring Regimen"] {
        let mut game = with_lesson(p);
        let first = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let second = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, source, None);
        learn(&mut game, p);
        assert_eq!(visible(&game, p, source).zone, Zone::Battlefield);
        act(&mut game, Action::DeclineOutsideCards);
        settle(&mut game);
        if name == "Poet's Quill" {
            for recipient in [first, second] {
                act(&mut game, activate(source, 0));
                reject(&mut game, target(enemy));
                act(&mut game, target(recipient));
                if game.legal_actions().contains(&Action::FinishTargets) {
                    act(&mut game, Action::FinishTargets);
                }
                reject(
                    &mut game,
                    Action::PayCosts {
                        payment: [0, 0, 0, 0, 0, 2],
                    },
                );
                act(
                    &mut game,
                    Action::PayCosts {
                        payment: [0, 0, 1, 0, 0, 1],
                    },
                );
                settle(&mut game);
                assert!(
                    visible(&game, p, recipient)
                        .keywords
                        .contains(Keywords::LIFELINK)
                );
                assert_eq!(
                    visible(&game, p, recipient).power,
                    if recipient == first { 4 } else { 3 }
                );
            }
            assert!(
                !visible(&game, p, first)
                    .keywords
                    .contains(Keywords::LIFELINK)
            );
            assert_eq!(visible(&game, p, first).power, 3);
        } else if name == "Sparring Regimen" {
            reach(&mut game, &Action::Attack { card: first });
            for id in [first, second] {
                act(&mut game, Action::Attack { card: id });
            }
            act(&mut game, Action::FinishAttackers);
            reach(&mut game, &target(first));
            reject(&mut game, target(enemy));
            act(&mut game, target(first));
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
            settle(&mut game);
            assert_eq!(
                visible(&game, p, first).counters.get(CounterKind::PlusOne),
                1
            );
            assert!(!visible(&game, p, first).tapped);
            assert!(visible(&game, p, second).tapped);
            assert_eq!(
                visible(&game, p, second).counters.get(CounterKind::PlusOne),
                0
            );
        }
    }
}

#[test]
fn targeting_an_illusion_with_a_spell_and_targeting_it_with_an_entry_ability_diverge() {
    let p = Player::P0;
    let mut game = with_lesson(p);
    let illusion = put(&mut game, p, "Dream Strix", Zone::Battlefield);
    let coach = put(&mut game, p, "Dueling Coach", Zone::Hand);
    let pump = put(&mut game, p, "Giant Growth", Zone::Hand);
    assert!(
        visible(&game, p, illusion)
            .keywords
            .contains(Keywords::FLYING)
    );
    cast(&mut game, coach, None);
    reach(&mut game, &target(illusion));
    act(&mut game, target(illusion));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(
        visible(&game, p, illusion)
            .counters
            .get(CounterKind::PlusOne),
        1
    );
    cast(&mut game, pump, Some(Target::Card(illusion)));
    learn(&mut game, p);
    assert_eq!(visible(&game, p, illusion).zone, Zone::Graveyard);
    assert!(
        game.observe(p)
            .stack
            .iter()
            .any(|item| item.source().is_some_and(|s| s.id == pump))
    );
    act(&mut game, Action::DeclineOutsideCards);
    settle(&mut game);
    assert_eq!(visible(&game, p, pump).zone, Zone::Graveyard);
}

#[test]
fn an_exiled_eyetwitch_stays_silent_and_a_stolen_ones_death_teaches_its_last_controller() {
    let p = Player::P1;
    let mut game = with_lesson(p);
    let eye = put(&mut game, p.other(), "Eyetwitch", Zone::Battlefield);
    let control = put(&mut game, p, "Confiscate", Zone::Hand);
    let damage = put(&mut game, p, "Shock", Zone::Hand);
    let exile = put(&mut game, p, "Resculpt", Zone::Hand);
    cast(&mut game, control, Some(Target::Card(eye)));
    settle(&mut game);
    assert!(visible(&game, p, eye).keywords.contains(Keywords::FLYING));
    let mut removed = game.clone();
    cast(&mut removed, exile, Some(Target::Card(eye)));
    settle(&mut removed);
    assert_eq!(visible(&removed, p, eye).zone, Zone::Exile);
    cast(&mut game, damage, Some(Target::Card(eye)));
    learn(&mut game, p);
    assert_eq!(visible(&game, p, eye).zone, Zone::Graveyard);
    assert_eq!(visible(&game, p, eye).owner, p.other());
    act(&mut game, Action::ChooseOutsideCard { index: 1 });
    settle(&mut game);
    assert_eq!(game.observe(p).sideboard_counts.unwrap()[p.index()], 1);
}
