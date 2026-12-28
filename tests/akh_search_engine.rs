//! Owned replacement of opposing library searches.
use crate::support::*;
use rustmage::CardName;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const LIMIT_SEARCH: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentLibrarySearchTopFour],
    }],
    ..CardRules::EMPTY
};

const REQUIRED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search_required(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 6,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: false,
        })],
    ),
    ..CardRules::EMPTY
};

const MIXED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchGraveyardHandAndOrLibrary(
            SearchFilter::Creature,
        )],
    ),
    ..CardRules::EMPTY
};

const LIBRARY_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchLibraryAndOrGraveyardToHand(
            SearchFilter::Creature,
        )],
    ),
    ..CardRules::EMPTY
};

const SURVEIL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::surveil(6)]),
    ..CardRules::EMPTY
};

fn begin(game: &mut Game, player: Player, spell: Card) {
    let source = spawn(game, player, spell, Zone::Hand);
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn search_provider() -> Card {
    Card::from_name("Bear Cub").unwrap()
}

fn search_spell() -> Card {
    Card::from_name("Opt").unwrap()
}

fn mixed_library(game: &mut Game, player: Player) -> [CardId; 5] {
    [
        "Hill Giant",
        "Island",
        "Llanowar Elves",
        "Forest",
        "Grizzly Bears",
    ]
    .map(|name| put(game, player, name, Zone::Library))
}

#[test]
fn restricted_required_search_has_a_frozen_four_card_private_cohort() {
    let provider = search_provider();
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH), (spell, &REQUIRED)]);

    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        spawn(&mut game, opponent, provider, Zone::Battlefield);
        let [fifth, first, second, third, fourth] = mixed_library(&mut game, player);
        let cohort = [first, second, third, fourth];
        let rng = game.state.rng;
        let library = game.state.players[player.index()].library.clone();

        begin(&mut game, player, spell);
        let view = game.observe(player).search_choice.unwrap();
        assert_eq!(view.minimum, 4);
        assert_eq!(
            view.cards
                .iter()
                .map(|card| card.reference.card)
                .collect::<Vec<_>>(),
            cohort,
        );
        assert!(game.observe(opponent).search_choice.is_none());
        assert!(game.observe(opponent).zone_reveals.is_empty());
        reject(&mut game, Action::ChooseSearch { card: fifth });
        reject(&mut game, Action::FinishSearch);

        act(&mut game, Action::ChooseSearch { card: first });
        let checkpoint = game.snapshot();
        let next = Action::ChooseSearch { card: second };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == next)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, next);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), checkpoint);
        reject(&mut indexed, Action::ChooseSearch { card: fifth });

        for card in [third, fourth] {
            act(&mut game, Action::ChooseSearch { card });
        }
        reject(&mut game, Action::ChooseSearch { card: fifth });
        act(&mut game, Action::FinishSearch);
        for card in cohort {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
        }
        let mut expected_library = library[..library.len() - cohort.len()].to_vec();
        let mut expected_rng = rng;
        expected_rng.shuffle(&mut expected_library);
        assert_eq!(
            &game.state.players[player.index()].library[..],
            expected_library.as_slice()
        );
        assert_eq!(game.state.rng, expected_rng);
        assert_eq!(game.object_view(fifth).zone, Zone::Library);
        assert!(game.observe(opponent).zone_reveals.is_empty());
    }
}

#[test]
fn restricted_mixed_search_limits_only_the_library_branch() {
    let provider = search_provider();
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH), (spell, &MIXED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player.other(), provider, Zone::Battlefield);
    let [fifth, _, inside, _, _] = mixed_library(&mut game, player);
    let hand = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let grave = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let rng = game.state.rng;
    begin(&mut game, player, spell);
    act(
        &mut game,
        Action::ChooseGraveyardHandLibrarySearchZones {
            graveyard: true,
            hand: true,
            library: true,
        },
    );
    let view = game.observe(player).hand_library_search.unwrap();
    let cards = view.cards.unwrap();
    assert_eq!(view.minimum, Some(1));
    assert!(cards.iter().all(|card| card.reference.card != fifth));
    for id in [hand, grave, inside] {
        assert!(cards.iter().any(|card| card.reference.card == id));
    }
    let other = game.observe(player.other()).hand_library_search.unwrap();
    assert!(other.cards.is_none() && other.selected.is_none());
    reject(&mut game, Action::ChooseSearch { card: fifth });
    reject(&mut game, Action::FinishSearch);
    act(&mut game, Action::ChooseSearch { card: grave });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(grave).zone, Zone::Battlefield);
    assert_ne!(game.state.rng, rng);
}

#[test]
fn restricted_zone_search_and_prohibition_keep_the_public_graveyard_available() {
    let provider = search_provider();
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH), (spell, &LIBRARY_GRAVEYARD)]);
    let player = Player::P1;
    let mut game = scenario(player);
    spawn(&mut game, player.other(), provider, Zone::Battlefield);
    let [fifth, _, inside, _, _] = mixed_library(&mut game, player);
    let grave = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let mut prohibited = game.clone();
    let ashiok = put(
        &mut prohibited,
        player.other(),
        "Ashiok, Dream Render",
        Zone::Battlefield,
    );
    prohibited.add_counter(ashiok, CounterKind::Loyalty, 5);
    let both = Action::ChooseSearchZones {
        library: true,
        graveyard: true,
    };
    let grave_only = Action::ChooseSearchZones {
        library: false,
        graveyard: true,
    };
    begin(&mut prohibited, player, spell);
    assert_eq!(prohibited.object_view(ashiok).zone, Zone::Battlefield);
    reject(&mut prohibited, both.clone());
    let rng = prohibited.state.rng;
    act(&mut prohibited, grave_only);
    reject(&mut prohibited, Action::ChooseSearch { card: inside });
    act(&mut prohibited, Action::ChooseSearch { card: grave });
    act(&mut prohibited, Action::FinishSearch);
    assert_eq!(prohibited.object_view(grave).zone, Zone::Hand);
    assert_eq!(prohibited.state.rng, rng);

    begin(&mut game, player, spell);
    act(&mut game, both);
    let cards = game.observe(player).zone_search.unwrap().cards.unwrap();
    assert!(cards.iter().all(|card| card.reference.card != fifth));
    assert!(
        game.observe(player.other())
            .zone_search
            .unwrap()
            .cards
            .is_none()
    );
    reject(&mut game, Action::ChooseSearch { card: fifth });
    act(&mut game, Action::ChooseSearch { card: inside });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(inside).zone, Zone::Hand);
}

#[test]
fn restricted_search_on_opponents_library_uses_the_searchers_controller() {
    let provider = search_provider();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH)]);
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(player);
    spawn(&mut game, owner, provider, Zone::Battlefield);
    let names = ["Plains", "Plains", "Forest", "Island", "Mountain"];
    let [fifth, inside, _, _, _] = names.map(|name| put(&mut game, owner, name, Zone::Library));
    let hand = put(&mut game, owner, "Plains", Zone::Hand);
    let grave = put(&mut game, owner, "Plains", Zone::Graveyard);
    let source = put(&mut game, player, "The Stone Brain", Zone::Battlefield);
    let announcement = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    if game.legal_actions().contains(&announcement) {
        act(&mut game, announcement);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(owner),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
    } else {
        choose(&mut game, |action| {
            matches!(action, Action::Activate {
            card, ability: 0, target: Some(Target::Player(target)), ..
        } if *card == source && *target == owner)
        });
    }
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Plains").unwrap()),
        },
    );
    let view = game.observe(player).effect_choice.unwrap();
    let cards = view.inspected_cards.unwrap();
    assert!(cards.iter().all(|card| card.reference.card != fifth));
    assert!(cards.iter().any(|card| card.reference.card == inside));
    assert!(cards.iter().any(|card| card.reference.card == hand));
    assert!(game.observe(owner).effect_choice.is_none());

    let select = |game: &Game, card| Action::SelectResolutionExile {
        object: game.object_ref(card),
    };
    let outside = select(&game, fifth);
    reject(&mut game, outside);
    for card in [inside, hand, grave] {
        let action = select(&game, card);
        act(&mut game, action);
    }
}

#[test]
fn restricted_legendary_search_keeps_the_found_subset_public_at_the_split() {
    let provider = search_provider();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player.other(), provider, Zone::Battlefield);
    let fifth = put(&mut game, player, "Muldrotha, the Gravetide", Zone::Library);
    let found = put(&mut game, player, "Krenko, Mob Boss", Zone::Library);
    for name in ["Forest", "Island", "Plains"] {
        put(&mut game, player, name, Zone::Library);
    }
    begin(
        &mut game,
        player,
        Card::from_name("Turtles Forever").unwrap(),
    );
    act(
        &mut game,
        Action::ChooseLegendarySearchZones {
            library: true,
            outside: false,
        },
    );
    let view = game.observe(player).legendary_split_search.unwrap();
    assert_eq!(view.library.len(), 4);
    assert_eq!(view.library_candidates, [game.object_ref(found)]);
    assert!(
        game.observe(player.other())
            .legendary_split_search
            .is_none()
    );
    reject(&mut game, Action::ChooseSearch { card: fifth });
    act(&mut game, Action::ChooseSearch { card: found });
    act(&mut game, Action::FinishSearch);
    let other = game.observe(player.other()).legendary_split_search.unwrap();
    assert_eq!(other.found, [Card::from_name("Krenko, Mob Boss").unwrap()]);
    assert!(other.library.is_empty());
}

#[test]
fn library_look_still_inspects_beyond_four_cards() {
    let provider = search_provider();
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH), (spell, &SURVEIL)]);
    let player = Player::P1;
    let mut game = scenario(player);
    spawn(&mut game, player.other(), provider, Zone::Battlefield);
    let [fifth, _, _, _, _] = mixed_library(&mut game, player);
    begin(&mut game, player, spell);
    let view = game.observe(player).library_choice.unwrap();
    assert_eq!(view.remaining.len(), 6);
    assert!(
        view.remaining
            .iter()
            .any(|card| card.reference.card == fifth)
    );
    assert!(game.observe(player.other()).library_choice.is_none());
}

const SEQUENTIAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchWithoutShuffle(ONE_CARD),
            Instruction::SearchWithoutShuffle(ONE_CARD),
            Instruction::ShuffleAfterSearches,
        ],
    ),
    ..CardRules::EMPTY
};

const ONE_CARD: SearchSpec = SearchSpec {
    filter: SearchFilter::Any,
    maximum: 1,
    destination: SearchDestination::Hand,
    tapped: false,
    reveal: false,
};

const OTHER_PLAYER_SEARCHES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[Instruction::SearchFor {
            player: PlayerSet::Targeted,
            required: false,
            spec: ONE_CARD,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_new_search_takes_a_fresh_window_before_a_deferred_shuffle() {
    let provider = search_provider();
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH), (spell, &SEQUENTIAL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player.other(), provider, Zone::Battlefield);
    let [fifth, _, _, _, top] = mixed_library(&mut game, player);
    let rng = game.state.rng;
    begin(&mut game, player, spell);
    reject(&mut game, Action::ChooseSearch { card: fifth });
    act(&mut game, Action::ChooseSearch { card: top });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.rng, rng);

    act(&mut game, Action::ChooseSearch { card: fifth });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(fifth).zone, Zone::Hand);
    assert_ne!(game.state.rng, rng);
}

#[test]
fn the_actual_searcher_can_be_the_opponent_of_the_effect_controller() {
    let provider = search_provider();
    let spell = search_spell();
    let _rules =
        fixture_rules::activate(&[(provider, &LIMIT_SEARCH), (spell, &OTHER_PLAYER_SEARCHES)]);
    let controller = Player::P0;
    let searcher = controller.other();
    let mut game = scenario(controller);
    spawn(&mut game, controller, provider, Zone::Battlefield);
    let [fifth, _, _, _, top] = mixed_library(&mut game, searcher);
    let source = spawn(&mut game, controller, spell, Zone::Hand);
    cast(&mut game, source, Some(Target::Player(searcher)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(searcher));
    assert!(game.observe(controller).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: fifth });
    act(&mut game, Action::ChooseSearch { card: top });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn restricted_listing_only_visits_the_frozen_candidates_at_both_widths() {
    let provider = search_provider();
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH), (spell, &REQUIRED)]);
    let player = Player::P0;
    for width in [24, 96] {
        let mut game = scenario(player);
        for _ in 0..width {
            spawn(&mut game, player.other(), provider, Zone::Battlefield);
            put(&mut game, player, "Island", Zone::Library);
        }
        let [fifth, _, _, _, _] = mixed_library(&mut game, player);
        Game::take_library_search_window_work();
        begin(&mut game, player, spell);
        assert_eq!(Game::take_library_search_window_work().0, 1);
        let visible = game.legal_actions();
        assert_eq!(
            visible
                .iter()
                .filter(|action| matches!(action, Action::ChooseSearch { .. }))
                .count(),
            4,
        );
        assert_eq!(Game::take_library_search_window_work(), (0, 4));
        reject(&mut game, Action::ChooseSearch { card: fifth });
        assert_eq!(Game::take_library_search_window_work(), (0, 4));
    }
}

#[test]
fn blanked_creature_providers_do_not_replace_the_search() {
    let provider = search_provider();
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_SEARCH), (spell, &REQUIRED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    for _ in 0..16 {
        spawn(&mut game, player.other(), provider, Zone::Battlefield);
    }
    let curse = put(&mut game, player, "Overwhelming Splendor", Zone::Hand);
    cast(&mut game, curse, Some(Target::Player(player.other())));
    settle(&mut game);

    let [fifth, _, _, _, _] = mixed_library(&mut game, player);
    Game::take_library_search_window_work();
    begin(&mut game, player, spell);
    assert_eq!(Game::take_library_search_window_work(), (0, 0));
    assert_eq!(game.observe(player).search_choice.unwrap().minimum, 6);
    act(&mut game, Action::ChooseSearch { card: fifth });
}

mod choices;

mod opponent_choices;
