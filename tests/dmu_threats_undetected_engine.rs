//! Distinct-power search and public opponent assignment of exact found cards.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchDistinctPowers(SearchSpec {
            filter: SearchFilter::Creature,
            maximum: 4,
            destination: SearchDestination::OpponentChosenShuffleRestHand { shuffle: 2 },
            tapped: false,
            reveal: true,
        })],
    ),
    ..CardRules::EMPTY
};
const NEGATIVE: CardRules = CardRules {
    effect: Effect::Creature(-2, 3),
    ..CardRules::EMPTY
};

fn begin_search(game: &mut Game, player: Player, template: Card) {
    let spell = spawn(game, player, template, Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(game.observe(player).search_choice.unwrap().distinct_powers);
}

#[test]
fn every_found_count_shuffles_only_the_cards_that_stay_in_the_library() {
    let template = Card::from_name("Divination").unwrap();
    let negative = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(template, &SEARCH), (negative, &NEGATIVE)]);
    for count in 0..=4 {
        let player = if count % 2 == 0 {
            Player::P0
        } else {
            Player::P1
        };
        let mut game = scenario(player);
        for _ in 0..2 {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        let candidates = [
            spawn(&mut game, player, negative, Zone::Library),
            put(
                &mut game,
                player,
                "Lumra, Bellow of the Woods",
                Zone::Library,
            ),
            put(&mut game, player, "Aegis Turtle", Zone::Library),
            put(&mut game, player, "Gingerbrute", Zone::Library),
        ];
        let equal_negative = spawn(&mut game, player, negative, Zone::Library);
        let equal_cda = put(&mut game, player, "Bear Cub", Zone::Library);
        let extra = spawn(
            &mut game,
            player,
            Card::from_name("Shivan Dragon").unwrap(),
            Zone::Library,
        );
        let hidden = put(&mut game, player, "Opt", Zone::Library);
        let vehicle = put(&mut game, player, "Lumbering Worldwagon", Zone::Library);
        let rival = put(&mut game, player.other(), "Bear Cub", Zone::Library);
        let exact = candidates.map(|card| game.object_ref(card));
        assert_eq!(
            candidates.map(|card| game.object_view(card).power),
            [-2, 2, 0, 1]
        );

        begin_search(&mut game, player, template);
        reject(&mut game, Action::ChooseSearch { card: hidden });
        reject(&mut game, Action::ChooseSearch { card: vehicle });
        reject(&mut game, Action::ChooseSearch { card: rival });
        for &card in &candidates[..count] {
            act(&mut game, Action::ChooseSearch { card });
            let observer = game.observe(player.other());
            assert!(observer.search_choice.is_none());
            assert!(observer.search_distribution.is_none());
            assert!(observer.zone_reveals.is_empty());
            if card == candidates[0] {
                reject(
                    &mut game,
                    Action::ChooseSearch {
                        card: equal_negative,
                    },
                );
            }
            if card == candidates[1] {
                reject(&mut game, Action::ChooseSearch { card: equal_cda });
            }
        }
        if count == 4 {
            reject(&mut game, Action::ChooseSearch { card: extra });
        }

        let to_hand = &candidates[2..count.max(2)];
        let library = &game.state.players[player.index()].library;
        let mut expected = library
            .iter()
            .copied()
            .filter(|id| !to_hand.contains(id))
            .collect::<Vec<_>>();
        let mut expected_rng = game.state.rng;
        expected_rng.shuffle(&mut expected);
        let rival_library = game.state.players[player.other().index()].library.clone();

        act(&mut game, Action::FinishSearch);
        if count > 2 {
            assert_eq!(game.actor(), Some(player.other()));
            for viewer in [player, player.other()] {
                let public = game.observe(viewer);
                assert!(public.search_choice.is_none());
                let distribution = public.search_distribution.unwrap();
                assert_eq!(distribution.shuffle_count, Some(2));
                assert_eq!(distribution.shuffled, Some(Vec::new()));
                assert_eq!(
                    distribution
                        .candidates
                        .iter()
                        .map(|card| card.reference)
                        .collect::<Vec<_>>(),
                    exact[..count]
                );
            }
            let unrelated = game.object_ref(extra);
            reject(&mut game, Action::ChooseSearchShuffle { object: unrelated });
            let stale = ObjectRef {
                generation: exact[0].generation + 1,
                ..exact[0]
            };
            reject(&mut game, Action::ChooseSearchShuffle { object: stale });

            let first = Action::ChooseSearchShuffle { object: exact[0] };
            act(&mut game, first.clone());
            reject(&mut game, first);
            assert_eq!(
                game.observe(player).search_distribution.unwrap().shuffled,
                Some(vec![exact[0]])
            );
            let second = Action::ChooseSearchShuffle { object: exact[1] };
            let saved = game.snapshot();
            let mut indexed = game.clone();
            let index = game
                .legal_actions()
                .iter()
                .position(|action| *action == second)
                .unwrap();
            indexed
                .apply_index(player.other(), game.revision(), index)
                .unwrap();
            act(&mut game, second);
            assert_eq!(indexed.snapshot(), game.snapshot());
            indexed.restore(&saved).unwrap();
            act(
                &mut indexed,
                Action::ChooseSearchShuffle { object: exact[2] },
            );
            assert_eq!(indexed.object_view(candidates[1]).zone, Zone::Hand);
            assert_eq!(indexed.object_view(candidates[2]).zone, Zone::Library);
        } else {
            assert!(game.observe(player.other()).search_distribution.is_none());
        }
        assert_eq!(game.state.rng, expected_rng);
        assert_eq!(
            game.state.players[player.index()].library.as_slice(),
            expected.as_slice()
        );
        assert_eq!(
            game.state.players[player.other().index()].library,
            rival_library
        );
        assert_eq!(game.hand_count(player), count.saturating_sub(2));
        let public = game.observe(player.other());
        for card in to_hand {
            assert!(public.known_hand.contains(&game.object_ref(*card)));
        }
        for object in &exact[..count.min(2)] {
            assert_eq!(game.object_ref(object.card), *object);
            assert_eq!(game.object_view(object.card).zone, Zone::Library);
        }
    }
}
