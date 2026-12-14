//! Nonbasic-name selection and exact private exile compensation.

use crate::support::*;
use rustmage::{Card, CardName};
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ZOMBIE: Card = Card::from_catalogue_id(5258);
const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ChooseNonbasicCardName,
            Instruction::ExileTargetNamedCardsCreateHandExileTokens(ZOMBIE),
        ],
    ),
    ..CardRules::EMPTY
};

fn choose_name(name: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    }
}

fn select(game: &Game, id: CardId) -> Action {
    Action::SelectResolutionExile {
        object: game.object_ref(id),
    }
}

#[test]
fn nonbasic_land_search_creates_tokens_only_for_exiles_from_the_hidden_hand() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    for player in [Player::P0, Player::P1] {
        let owner = player.other();
        let mut game = scenario(player);
        let hand = (0..6)
            .map(|_| put(&mut game, owner, "Evolving Wilds", Zone::Hand))
            .collect::<Vec<_>>();
        let library = put(&mut game, owner, "Evolving Wilds", Zone::Library);
        let grave = put(&mut game, owner, "Evolving Wilds", Zone::Graveyard);
        let distinct = put(&mut game, owner, "Negate", Zone::Hand);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(owner)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(
            game.observe(player).entry_value.unwrap().kind,
            EntryChoiceKind::NonbasicCardName
        );
        for basic in [
            "Plains",
            "Snow-Covered Forest",
            "Wastes",
            "Snow-Covered Wastes",
        ] {
            reject(&mut game, choose_name(basic));
        }
        act(&mut game, choose_name("Evolving Wilds"));
        let own_view = game.observe(player);
        let choice = own_view.effect_choice.unwrap();
        assert!(
            choice
                .inspected_cards
                .unwrap()
                .iter()
                .any(|card| card.id == distinct)
        );
        let other_view = game.observe(owner);
        assert!(other_view.effect_choice.is_none());
        assert_eq!(
            other_view.chosen_card_name,
            CardName::from_name("Evolving Wilds")
        );
        let invalid = select(&game, distinct);
        reject(&mut game, invalid);

        let saved = game.snapshot();
        let first = select(&game, hand[0]);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == first)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, first);
        let ids = [hand[1], hand[2], hand[3], hand[4], grave, library];
        for id in ids {
            let action = select(&game, id);
            act(&mut game, action.clone());
            act(&mut indexed, action);
        }
        act(&mut game, Action::FinishSearch);
        act(&mut indexed, Action::FinishSearch);
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        for id in ids.into_iter().chain([hand[0]]) {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(game.object_view(hand[5]).zone, Zone::Hand);
        let tokens = game.controlled_token_ids(owner).collect::<Vec<_>>();
        assert_eq!(tokens.len(), 5);
        for id in tokens {
            let token = game.object_view(id);
            assert_eq!(
                (token.owner, token.controller, token.colors),
                (owner, owner, 4)
            );
            assert_eq!((token.power, token.toughness), (2, 2));
            assert!(token.has_subtype("Zombie"));
        }
        assert_eq!(game.controlled_token_ids(player).count(), 0);
        assert_eq!(game.state.players[owner.index()].cards_drawn_this_turn, 0);

        indexed.restore(&saved).unwrap();
        let rng = indexed.state.rng;
        act(&mut indexed, Action::FinishSearch);
        settle(&mut indexed);
        assert_ne!(rng, indexed.state.rng);
        assert_eq!(indexed.controlled_token_ids(owner).count(), 0);
        assert_eq!(indexed.object_view(hand[0]).zone, Zone::Hand);
        assert_eq!(indexed.object_view(library).zone, Zone::Library);
    }
}
