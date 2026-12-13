//! Chosen-X searches, intervening public reveals, and separately controlled entries.
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const CREATURE_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchLibraryGraveyardCreaturesDifferentNamesUpToX(SearchSpec {
                filter: SearchFilter::Creature,
                maximum: 4,
                destination: SearchDestination::OpponentChosenShuffleRestBattlefield { shuffle: 2 },
                tapped: false,
                reveal: true,
            }),
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const ALTERNATIVE: ManaCost = ManaCost {
    generic: 3,
    colored: [0, 0, 0, 0, 1, 0],
};
const fn deploy(to_opponent: bool, amount: u16) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::DeployRevealedSearchResult {
            to_opponent,
            tapped: true,
        },
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 2,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
        },
        amount,
        optional_skip: None,
    }
}
const LAND_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchWithoutShuffle(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 4,
                destination: SearchDestination::RememberRevealed,
                tapped: false,
                reveal: true,
            }),
            Instruction::IfPrintedManaAlternative {
                cost: ALTERNATIVE,
                paid: true,
                skip: 1,
            },
            deploy(true, 1),
            deploy(false, 2),
            Instruction::PutRemainingRevealedSearchInHand,
            Instruction::ShuffleAfterSearches,
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ALTERNATIVE)],
    }],
    ..CardRules::EMPTY
};

fn apply_both(game: &mut Game, action: Action) {
    let root = game.snapshot();
    let mut branch = game.clone();
    let index = branch
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .expect("legal action index");
    branch
        .apply_index(branch.actor().unwrap(), branch.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(branch.snapshot(), game.snapshot());
    branch.restore(&root).unwrap();
    assert_eq!(branch.snapshot(), root);
}

#[test]
fn both_zones_share_the_x_and_name_limits_and_only_the_revealed_cards_get_assigned() {
    let card = Card::from_name("Silver Scrutiny").unwrap();
    let _rules = fixture_rules::activate(&[(card, &CREATURE_SEARCH)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let candidates = [
        put(&mut game, player, "Bear Cub", Zone::Graveyard),
        put(&mut game, player, "Grizzly Bears", Zone::Library),
        put(&mut game, player, "Goblin Piker", Zone::Graveyard),
        put(&mut game, player, "Aegis Turtle", Zone::Library),
    ];
    let duplicate = put(&mut game, player, "Bear Cub", Zone::Library);
    let too_large = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let not_a_creature = put(&mut game, player, "Shock", Zone::Library);
    let rival = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let spell = spawn(&mut game, player, card, Zone::Hand);
    for action in [
        Action::AnnounceCast { card: spell },
        Action::ChooseX { value: 2 },
    ] {
        act(&mut game, action);
    }
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let view = game.observe(player).search_choice.unwrap();
    assert!(view.include_graveyard);
    assert!(
        view.cards
            .iter()
            .any(|card| card.id == candidates[0] && card.zone == Zone::Graveyard)
    );
    assert!(game.observe(player.other()).search_choice.is_none());
    let root = game.snapshot();
    let exact = candidates.map(|id| game.object_ref(id));
    for count in 0usize..=4 {
        game.restore(&root).unwrap();
        for card in [rival, too_large, not_a_creature] {
            reject(&mut game, Action::ChooseSearch { card });
        }
        for &card in &candidates[..count] {
            act(&mut game, Action::ChooseSearch { card });
            reject(&mut game, Action::ChooseSearch { card: duplicate });
            let other = game.observe(player.other());
            assert!(
                other.search_choice.is_none()
                    && other.search_distribution.is_none()
                    && other.zone_reveals.is_empty()
            );
        }
        apply_both(&mut game, Action::FinishSearch);
        if count > 2 {
            assert_eq!(game.actor(), Some(player.other()));
            for viewer in [player, player.other()] {
                let view = game.observe(viewer).search_distribution.unwrap();
                assert_eq!(view.shuffle_count, Some(2));
                assert_eq!(usize::from(view.battlefield_count), count - 2);
                assert_eq!(
                    view.candidates
                        .into_iter()
                        .map(|v| v.reference)
                        .collect::<Vec<_>>(),
                    exact[..count]
                );
            }
            let unrelated = game.object_ref(duplicate);
            reject(&mut game, Action::ChooseSearchShuffle { object: unrelated });
            let first = Action::ChooseSearchShuffle { object: exact[0] };
            apply_both(&mut game, first.clone());
            reject(&mut game, first);
            apply_both(&mut game, Action::ChooseSearchShuffle { object: exact[1] });
        }
        settle(&mut game);
        for (i, &id) in candidates.iter().enumerate() {
            let expected = if i >= count {
                if i % 2 == 0 {
                    Zone::Graveyard
                } else {
                    Zone::Library
                }
            } else if i < 2 {
                Zone::Library
            } else {
                Zone::Battlefield
            };
            assert_eq!(game.object_view(id).zone, expected);
            if i < count && (i == 0 || i >= 2) {
                assert_ne!(game.object_ref(id), exact[i]);
            }
        }
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
    }
}

#[test]
fn a_graveyard_entry_prohibition_leaves_the_library_entrant_and_opponents_shuffle_intact() {
    let card = Card::from_name("Silver Scrutiny").unwrap();
    let _rules = fixture_rules::activate(&[(card, &CREATURE_SEARCH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(
        &mut game,
        player.other(),
        "Soulless Jailer",
        Zone::Battlefield,
    );
    let shuffled = put(&mut game, player, "Goblin Piker", Zone::Graveyard);
    let stayed = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let found = put(&mut game, player, "Bear Cub", Zone::Library);
    let entered = put(&mut game, player, "Aegis Turtle", Zone::Library);
    let stayed_ref = game.object_ref(stayed);
    let spell = spawn(&mut game, player, card, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for card in [shuffled, stayed, found, entered] {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    for card in [shuffled, found] {
        let object = game.object_ref(card);
        apply_both(&mut game, Action::ChooseSearchShuffle { object });
    }
    settle(&mut game);
    assert_eq!(game.object_view(shuffled).zone, Zone::Library);
    assert_eq!(game.object_view(found).zone, Zone::Library);
    assert_eq!(game.object_view(entered).zone, Zone::Battlefield);
    assert_eq!(game.object_view(stayed).zone, Zone::Graveyard);
    assert_eq!(game.object_ref(stayed), stayed_ref);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn a_printed_land_search_alternative_places_the_opponents_land_before_both_of_yours() {
    let card = Card::Divination;
    let _rules = fixture_rules::activate(&[(card, &LAND_SEARCH)]);
    for alternate in [false, true] {
        let player = Player::P0;
        let mut game = scenario(player);
        let lands = ["Island", "Mountain", "Plains", "Swamp"]
            .map(|name| put(&mut game, player, name, Zone::Library));
        let spell = spawn(&mut game, player, card, Zone::Hand);
        let hidden = put(&mut game, player, "Bear Cub", Zone::Library);
        let action = if alternate {
            Action::AnnouncePrintedManaAlternative {
                object: game.object_ref(spell),
                face: CastFace::Normal,
                cost: ALTERNATIVE,
                flash_surcharge: false,
                origin: PaidCastOrigin::Ordinary,
            }
        } else {
            Action::AnnounceCast { card: spell }
        };
        act(&mut game, action);
        pay(&mut game);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let root = game.snapshot();
        for count in 0usize..=4 {
            game.restore(&root).unwrap();
            reject(&mut game, Action::ChooseSearch { card: hidden });
            for &card in &lands[..count] {
                act(&mut game, Action::ChooseSearch { card });
                reject(&mut game, Action::ChooseSearch { card });
                assert!(
                    game.observe(player.other())
                        .revealed_search_cards
                        .is_empty()
                );
            }
            apply_both(&mut game, Action::FinishSearch);
            let give = usize::from(alternate && count != 0);
            let own = (count - give).min(2);
            for (index, &land) in lands[..give + own].iter().enumerate() {
                assert_eq!(game.actor(), Some(player));
                let start = if give == 1 && index > 0 { 1 } else { 0 };
                for viewer in [player, player.other()] {
                    let shown = game.observe(viewer).revealed_search_cards;
                    assert_eq!(
                        shown.iter().map(|c| c.id).collect::<Vec<_>>(),
                        lands[start..count]
                    );
                }
                let invalid = game.object_ref(hidden);
                reject(&mut game, Action::ChooseEffectObject { object: invalid });
                let object = game.object_ref(land);
                apply_both(&mut game, Action::ChooseEffectObject { object });
                if index == 0 && give != 0 {
                    assert_eq!(game.object_view(land).controller, player.other());
                } else if index + 1 < give + own {
                    assert_eq!(game.object_view(land).zone, Zone::Library);
                }
            }
            settle(&mut game);
            let public = game.observe(player.other());
            assert!(public.revealed_search_cards.is_empty());
            for (i, &id) in lands.iter().enumerate() {
                let view = game.object_view(id);
                assert_eq!(view.owner, player);
                if i < give + own {
                    assert_eq!(view.zone, Zone::Battlefield);
                    assert!(view.tapped);
                    assert_eq!(
                        view.controller,
                        if i < give { player.other() } else { player }
                    );
                } else if i < count {
                    assert_eq!(view.zone, Zone::Hand);
                    assert!(public.known_hand.contains(&game.object_ref(id)));
                } else {
                    assert_eq!(view.zone, Zone::Library);
                }
            }
        }
    }
}
