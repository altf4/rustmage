use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const WISH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseOwnedExiledOrOutsideCardToHand(
            SearchFilter::Artifact,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn choose_exactly_one_owned_face_up_or_authorized_outside_artifact() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &WISH)]);
    let bow = Card::from_name("Short Bow").unwrap();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let mut pools = [Vec::new(), Vec::new()];
        pools[player.index()] = vec![Card::Forest, bow];
        let configured = Game::new_with_outside(
            Config {
                decks: [vec![Card::Forest; 7], vec![Card::Island; 7]],
                seed: 31273,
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
        let own = put(&mut game, player, "Candy Trail", Zone::Exile);
        let hidden = put(&mut game, player, "Candy Trail", Zone::Exile);
        game.remember_face_down_exile(game.object_ref(hidden), 1 << player.index(), None);
        let foreign = put(&mut game, player.other(), "Candy Trail", Zone::Exile);
        let other_zone = put(&mut game, player, "Candy Trail", Zone::Graveyard);
        let wrong_kind = put(&mut game, player, "Bear Cub", Zone::Exile);
        let top = game.top_library_card(player);
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        for card in [hidden, foreign, other_zone, wrong_kind] {
            reject(&mut game, Action::ChooseSearch { card });
        }
        for source in [
            CombinedSearchSource::Library,
            CombinedSearchSource::Graveyard,
        ] {
            reject(&mut game, Action::OpenCombinedSearchSource { source });
        }
        let mut declined = game.clone();
        act(&mut declined, Action::FinishSearch);
        assert_eq!(declined.object_view(own).zone, Zone::Exile);
        let select = Action::ChooseSearch { card: own };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &select)
            .unwrap();
        let before = game.snapshot();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, select);
        assert_eq!(indexed.snapshot(), game.snapshot());
        let mut exile = game.clone();
        act(&mut exile, Action::FinishSearch);
        assert_eq!(exile.object_view(own).zone, Zone::Hand);
        assert_eq!(exile.top_library_card(player), top);

        act(
            &mut game,
            Action::OpenCombinedSearchSource {
                source: CombinedSearchSource::Outside,
            },
        );
        assert_eq!(
            game.observe(player).zone_search.unwrap().outside_cards,
            Some(vec![Card::Forest, bow])
        );
        assert!(
            game.observe(player.other())
                .zone_search
                .unwrap()
                .outside_cards
                .is_none()
        );
        reject(&mut game, Action::ChooseCombinedOutsideCard { index: 0 });
        act(&mut game, Action::ChooseCombinedOutsideCard { index: 1 });
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.object_view(own).zone, Zone::Exile);
        assert!(
            game.observe(player.other())
                .known_hand
                .iter()
                .any(|known| game.object_view(known.card).card == bow)
        );
        assert_eq!(game.top_library_card(player), top);
        game.restore(&before).unwrap();
        assert_eq!(game.snapshot(), before);
    }
}
