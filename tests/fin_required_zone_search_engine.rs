//! A required search selects a zone before applying the public or hidden rules.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const FIND_ARTIFACT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchRequiredLibraryAndOrGraveyardToHand(
            SearchFilter::KindsManaValue {
                kinds: 16,
                minimum: 0,
                maximum: 2,
            },
        )],
    ),
    ..CardRules::EMPTY
};

fn zones(library: bool, graveyard: bool) -> Action {
    Action::ChooseSearchZones { library, graveyard }
}

#[test]
fn required_zone_search_preserves_public_selection_and_hidden_failure() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &FIND_ARTIFACT)]);
    let player = Player::P0;
    let mut parent = scenario(player);
    let public = put(&mut parent, player, "Swiftfoot Boots", Zone::Graveyard);
    let private = put(&mut parent, player, "Swiftfoot Boots", Zone::Library);
    let expensive = put(&mut parent, player, "Meteor Golem", Zone::Graveyard);
    let source = put(&mut parent, player, "Opt", Zone::Hand);
    let unchanged_library = parent.state.players[player.index()].library.clone();
    cast(&mut parent, source, None);
    act(&mut parent, Action::Pass);
    act(&mut parent, Action::Pass);
    assert_eq!(
        parent
            .legal_actions()
            .iter()
            .filter(|action| { matches!(action, Action::ChooseSearchZones { .. }) })
            .count(),
        3,
    );
    reject(&mut parent, zones(false, false));

    let mut graveyard = parent.clone();
    let mut indexed = parent.clone();
    let choice = zones(false, true);
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let revision = indexed.revision();
    act(&mut graveyard, choice);
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(indexed.snapshot(), graveyard.snapshot());
    reject(&mut graveyard, Action::FinishSearch);
    reject(&mut graveyard, Action::ChooseSearch { card: expensive });
    reject(&mut graveyard, Action::ChooseSearch { card: private });
    act(&mut graveyard, Action::ChooseSearch { card: public });
    act(&mut graveyard, Action::FinishSearch);
    settle(&mut graveyard);
    assert_eq!(graveyard.object_view(public).zone, Zone::Hand);
    assert_eq!(
        graveyard.state.players[player.index()].library,
        unchanged_library
    );
    assert!(
        graveyard
            .observe(player.other())
            .known_hand
            .contains(&graveyard.object_ref(public))
    );

    let mut library = parent.clone();
    act(&mut library, zones(true, false));
    assert!(
        library
            .legal_actions()
            .contains(&Action::ChooseSearch { card: private })
    );
    assert!(
        library
            .observe(player.other())
            .zone_search
            .unwrap()
            .cards
            .is_none()
    );
    act(&mut library, Action::FinishSearch);
    settle(&mut library);
    assert_eq!(library.object_view(private).zone, Zone::Library);
    assert_eq!(library.object_view(public).zone, Zone::Graveyard);

    act(&mut parent, zones(true, true));
    reject(&mut parent, Action::FinishSearch);
    act(&mut parent, Action::ChooseSearch { card: public });
    act(&mut parent, Action::ChooseSearch { card: private });
    act(&mut parent, Action::FinishSearch);
    settle(&mut parent);
    assert_eq!(parent.object_view(private).zone, Zone::Hand);
    assert_eq!(parent.object_view(public).zone, Zone::Graveyard);
}

const FIND_SPELL_ACROSS_SOURCES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchLibraryGraveyardOrOutsideToHand(
            SearchFilter::Kinds(4 | 8),
        )],
    ),
    ..CardRules::EMPTY
};

fn open(source: CombinedSearchSource) -> Action {
    Action::OpenCombinedSearchSource { source }
}

#[test]
fn combined_search_admits_one_private_outside_slot_and_shuffles_opened_library() {
    let opt = Card::from_name("Opt").unwrap();
    let negate = Card::from_name("Negate").unwrap();
    let disenchant = Card::from_name("Disenchant").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &FIND_SPELL_ACROSS_SOURCES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let mut pools = [Vec::new(), Vec::new()];
        pools[player.index()] = vec![Card::Forest, negate];
        pools[player.other().index()] = vec![disenchant, disenchant, disenchant];
        let configured = Game::new_with_outside(
            Config {
                decks: [vec![Card::Forest; 7], vec![Card::Forest; 7]],
                seed: 20261023,
                starting_player: player,
                deck_rules: DeckRules::Freeform,
            },
            OutsideGameConfig {
                mode: OutsideGameMode::CasualCollection,
                pools,
            },
        )
        .unwrap();
        game.state.outside_game = configured.state.outside_game;
        let source = put(&mut game, player, "Opt", Zone::Hand);
        let library = put(&mut game, player, "Disenchant", Zone::Library);
        let graveyard = put(&mut game, player, "Negate", Zone::Graveyard);
        let foreign = put(&mut game, player.other(), "Negate", Zone::Graveyard);
        cast(&mut game, source, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let rng_before = game.state.rng;
        reject(&mut game, Action::FinishSearch);
        reject(&mut game, Action::ChooseCombinedOutsideCard { index: 1 });
        let start = game.snapshot();

        let mut controlled = game.clone();
        controlled.schedule_player_control(player, player.other(), false);
        controlled.begin_player_control_turn();
        assert_eq!(controlled.actor(), Some(player.other()));
        assert!(
            controlled
                .observe(player.other())
                .owned_outside
                .is_some_and(|pools| {
                    pools[player.index()].is_none() && pools[player.other().index()].is_some()
                })
        );
        reject(&mut controlled, open(CombinedSearchSource::Outside));
        reject(
            &mut controlled,
            Action::ChooseCombinedOutsideCard { index: 1 },
        );
        let mut declined_outside = controlled.clone();
        act(&mut declined_outside, Action::FinishSearch);
        assert_eq!(declined_outside.state.rng, rng_before);
        assert_eq!(
            declined_outside.object_view(graveyard).zone,
            Zone::Graveyard
        );
        act(&mut controlled, open(CombinedSearchSource::Library));
        let controller_view = controlled.observe(player.other()).zone_search.unwrap();
        assert!(
            controller_view
                .cards
                .unwrap()
                .iter()
                .any(|card| card.reference == controlled.object_ref(library))
        );
        assert!(controller_view.outside_cards.is_none());
        assert!(controller_view.selected_outside.is_none());
        act(&mut controlled, Action::FinishSearch);

        let mut public = game.clone();
        act(&mut public, open(CombinedSearchSource::Graveyard));
        reject(&mut public, Action::FinishSearch);
        reject(&mut public, Action::ChooseSearch { card: foreign });
        act(&mut public, Action::ChooseSearch { card: graveyard });
        act(&mut public, Action::FinishSearch);
        settle(&mut public);
        assert_eq!(public.state.rng, rng_before);
        assert_eq!(public.object_view(graveyard).zone, Zone::Hand);
        assert!(
            public
                .observe(player.other())
                .known_hand
                .contains(&public.object_ref(graveyard))
        );

        act(&mut game, open(CombinedSearchSource::Outside));
        let own = game.observe(player).zone_search.unwrap();
        assert_eq!(own.outside_cards, Some(vec![Card::Forest, negate]));
        let opponent = game.observe(player.other());
        let hidden = opponent.zone_search.unwrap();
        assert_eq!(hidden.outside_open, Some(true));
        assert_eq!(hidden.outside_cards, None);
        assert_eq!(hidden.selected_outside, None);
        assert!(opponent.actions.is_empty());
        for index in [0, 2, u16::MAX] {
            reject(&mut game, Action::ChooseCombinedOutsideCard { index });
        }
        let select_outside = Action::ChooseCombinedOutsideCard { index: 1 };
        act(&mut game, select_outside.clone());
        assert_eq!(game.state.rng, rng_before);
        assert_eq!(
            game.observe(player).zone_search.unwrap().selected_outside,
            Some(1)
        );
        assert_eq!(
            game.observe(player.other())
                .zone_search
                .unwrap()
                .selected_outside,
            None
        );
        act(&mut game, open(CombinedSearchSource::Library));
        reject(&mut game, open(CombinedSearchSource::Library));
        act(&mut game, Action::ChooseSearch { card: library });
        let own = game.observe(player).zone_search.unwrap();
        assert_eq!(own.selected, Some(game.object_ref(library)));
        assert_eq!(own.selected_outside, None);
        act(&mut game, select_outside);
        assert_eq!(game.observe(player).zone_search.unwrap().selected, None);

        let pending = game.snapshot();
        let revision = game.revision();
        let finish = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::FinishSearch)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, finish).unwrap();
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert_ne!(game.state.rng, rng_before);
        assert_eq!(game.object_view(library).zone, Zone::Library);
        assert_eq!(game.object_view(graveyard).zone, Zone::Graveyard);
        assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
        let public = game.observe(player.other());
        let found = public
            .objects
            .iter()
            .find(|o| o.zone == Zone::Hand && o.owner == player && o.card == negate)
            .unwrap();
        assert!(public.known_hand.contains(&found.reference));
        assert_eq!(
            game.observe(player).owned_outside.unwrap()[player.index()],
            Some(vec![Card::Forest])
        );

        game.restore(&pending).unwrap();
        assert_eq!(
            game.apply_index(player, revision, finish),
            Err(Error::StaleRevision)
        );
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.snapshot(), indexed.snapshot());
        game.restore(&start).unwrap();
        assert_eq!(
            game.observe(player).owned_outside.unwrap()[player.index()],
            Some(vec![Card::Forest, negate])
        );
    }
}

#[test]
fn combined_search_can_finish_after_an_empty_outside_search_or_hidden_library_failure() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &FIND_SPELL_ACROSS_SOURCES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let library = put(&mut game, player, "Negate", Zone::Library);
    let graveyard = put(&mut game, player, "Negate", Zone::Graveyard);
    let source = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let rng_before = game.state.rng;
    let mut outside = game.clone();
    act(&mut outside, open(CombinedSearchSource::Outside));
    assert_eq!(
        outside.observe(player).zone_search.unwrap().outside_cards,
        Some(vec![])
    );
    act(&mut outside, Action::FinishSearch);
    assert_eq!(outside.state.rng, rng_before);
    assert_eq!(outside.object_view(graveyard).zone, Zone::Graveyard);

    act(&mut game, open(CombinedSearchSource::Library));
    act(&mut game, Action::FinishSearch);
    assert_ne!(game.state.rng, rng_before);
    assert_eq!(game.object_view(library).zone, Zone::Library);
    assert_eq!(game.object_view(graveyard).zone, Zone::Graveyard);
}
