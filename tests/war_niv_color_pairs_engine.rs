//! Shared exact-pair library selection and public reveal evidence.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const REVEAL_AND_SELECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 10,
                count: LibrarySelectionCount::DistinctTwoColorPairs,
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(10),
            destination: LibraryPickDestination::Hand,
            public: true,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};

fn resolve_pick(game: &mut Game, player: Player, source: Card) {
    let spell = spawn(game, player, source, Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn public_pair_selection_requires_each_pair_once_and_randomizes_exact_remainder() {
    let source = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REVEAL_AND_SELECT)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let below = put(&mut game, player, "Corpse Knight", Zone::Library);
        let revealed = [
            "Corpse Knight",
            "Corpse Knight",
            "Empyrean Eagle",
            "Moldervine Reclamation",
            "Skyknight Vanguard",
            "Rienne, Angel of Rebirth",
            "Shock",
            "Mountain",
            "Swamp",
            "Opt",
        ]
        .map(|name| put(&mut game, player, name, Zone::Library));
        resolve_pick(&mut game, player, source);
        assert_eq!(game.semantic_actor(), Some(player));
        let visible: Vec<_> = revealed.iter().rev().copied().collect();
        for viewer in [player, other] {
            let observation = game.observe(viewer);
            let selection = observation.library_selection.unwrap();
            assert!(selection.public);
            assert_eq!(
                selection
                    .remaining
                    .iter()
                    .map(|card| card.id)
                    .collect::<Vec<_>>(),
                visible
            );
            assert_eq!((selection.minimum, selection.maximum), (4, 4));
            let reveal_event: Vec<_> = observation
                .zone_reveals
                .iter()
                .filter(|event| event.owner == player && event.from == Zone::Library)
                .map(|event| event.card)
                .collect();
            assert_eq!(
                reveal_event,
                visible
                    .iter()
                    .map(|&id| game.object_view(id).card)
                    .collect::<Vec<_>>()
            );
        }
        reject(&mut game, Action::FinishLibrarySelection);
        for card in [below, revealed[5], revealed[6], revealed[7]] {
            reject(&mut game, Action::SelectLibrary { card });
        }
        let chosen = [revealed[0], revealed[2], revealed[3], revealed[4]];
        act(&mut game, Action::SelectLibrary { card: chosen[0] });
        reject(&mut game, Action::SelectLibrary { card: revealed[1] });
        reject(&mut game, Action::FinishLibrarySelection);
        for &card in &chosen[1..] {
            act(&mut game, Action::SelectLibrary { card });
        }
        reject(&mut game, Action::OrderLibraryBottom { card: revealed[1] });
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::FinishLibrarySelection)
            .unwrap();
        let rng = game.state.rng.0;
        act(&mut game, Action::FinishLibrarySelection);
        let completed = game.snapshot();
        game.restore(&saved).unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert!(game.snapshot() == completed);
        assert_ne!(game.state.rng.0, rng);
        assert_eq!(game.top_library_card(player), Some(below));

        let public = game.observe(other);
        assert!(public.library_selection.is_none());
        assert!(public.known_library_top[player.index()].is_none());
        for card in chosen {
            assert!(public.known_hand.contains(&game.object_ref(card)));
        }
        let library = &game.state.players[player.index()].library;
        let mut bottom = library[..revealed.len() - chosen.len()].to_vec();
        bottom.sort_unstable();
        assert_eq!(
            bottom,
            revealed
                .into_iter()
                .filter(|id| !chosen.contains(id))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn all_ten_pairs_can_be_chosen_and_an_empty_pair_set_finishes_without_picks() {
    let source = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(source, &REVEAL_AND_SELECT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let mut none = game.clone();
    resolve_pick(&mut none, player, source);
    let selection = none.library_selection_view(player).unwrap();
    assert_eq!((selection.minimum, selection.maximum), (0, 0));
    assert!(selection.candidates.is_empty());
    assert_eq!(selection.remaining.len(), 8);
    act(&mut none, Action::FinishLibrarySelection);
    assert_eq!(none.hand_count(player), 0);
    assert_eq!(none.state.players[player.index()].library.len(), 8);

    let pairs = [
        "Empyrean Eagle",
        "Tomebound Lich",
        "Ogre Siegebreaker",
        "Leafkin Avenger",
        "Ironroot Warlord",
        "Corpse Knight",
        "Lightning Stormkin",
        "Moldervine Reclamation",
        "Skyknight Vanguard",
        "Risen Reef",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    resolve_pick(&mut game, player, source);
    let selection = game.library_selection_view(player).unwrap();
    assert_eq!((selection.minimum, selection.maximum), (10, 10));
    for card in pairs {
        act(&mut game, Action::SelectLibrary { card });
    }
    let rng = game.state.rng.0;
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.state.rng.0, rng);
    assert_eq!(game.hand_count(player), 10);
    assert_eq!(game.state.players[player.index()].library.len(), 8);
}
