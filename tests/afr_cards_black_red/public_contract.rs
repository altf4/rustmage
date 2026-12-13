use super::{replay_observed_choice, support::*};
use rustmage_core::{cards::Card, engine::*};

#[test]
fn the_staged_black_red_ids_round_trip_through_real_decks_and_private_opening_hands() {
    // These are the 85 new physical identities, from collectors 87–172. The intervening reprint already has an ID.
    let cards: Vec<_> = (8508..=8592).map(Card::from_catalogue_id).collect();
    for (index, chunk) in cards.chunks(7).enumerate() {
        let player = [Player::P0, Player::P1][index % 2];
        let mut expected = chunk.to_vec();
        expected.resize(7, Card::Swamp);
        let mut decks = [vec![Card::Forest; 7], vec![Card::Forest; 7]];
        decks[player.index()] = expected.clone();
        let mut game = Game::new(Config {
            decks,
            seed: 17,
            starting_player: player,
            deck_rules: DeckRules::Freeform,
        })
        .unwrap();
        let own = game.observe(player);
        let other = game.observe(player.other());
        assert_eq!(own.players[player.index()].hand_count, 7);
        assert_eq!(other.players[player.index()].hand_count, 7);
        assert!(
            own.objects
                .iter()
                .all(|o| o.zone == Zone::Hand && o.owner == player)
        );
        assert!(
            other.objects.iter().all(|o| o.zone == Zone::Hand
                && o.owner == player.other()
                && o.card == Card::Forest)
        );
        let mut dealt: Vec<_> = own.objects.iter().map(|o| o.card).collect();
        expected.sort_unstable();
        dealt.sort_unstable();
        assert_eq!(dealt, expected);
        for card in chunk {
            let encoded = serde_json::to_value(card).unwrap();
            assert_eq!(encoded.as_str(), Some(card.name()));
            assert_eq!(serde_json::from_value::<Card>(encoded).unwrap(), *card);
        }
        assert!(own.actions.contains(&Action::Keep));
        assert!(!other.actions.contains(&Action::Keep));
        replay_observed_choice(&mut game, Action::Keep);
    }
}

#[test]
fn a_revealed_hand_is_public_and_only_the_caster_selects_the_exiled_incarnation() {
    const CHECK_FOR_TRAPS: Card = Card::from_catalogue_id(8513);
    const BURNING_HANDS: Card = Card::from_catalogue_id(8555);
    const HULKING_BUGBEAR: Card = Card::from_catalogue_id(8569);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        for (selected_card, loser) in [(BURNING_HANDS, opponent), (HULKING_BUGBEAR, player)] {
            let mut game = scenario(player);
            let spell = spawn(&mut game, player, CHECK_FOR_TRAPS, Zone::Hand);
            let instant = spawn(&mut game, opponent, BURNING_HANDS, Zone::Hand);
            let creature = spawn(&mut game, opponent, HULKING_BUGBEAR, Zone::Hand);
            let land = spawn(&mut game, opponent, Card::Forest, Zone::Hand);
            assert!(
                game.observe(player)
                    .objects
                    .iter()
                    .all(|o| o.id != instant && o.id != creature && o.id != land)
            );
            cast(&mut game, spell, Some(Target::Player(opponent)));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            let observed = game.observe(player);
            let choice = observed.hand_choice.unwrap();
            assert_eq!(choice.actor, player);
            assert_eq!(choice.victim, Some(opponent));
            assert!(game.observe(opponent).hand_choice.is_none());
            let inspected: Vec<_> = observed
                .objects
                .iter()
                .filter(|o| o.owner == opponent && o.zone == Zone::Hand)
                .collect();
            assert_eq!(inspected.len(), 3);
            for object in &inspected {
                assert!(
                    game.observe(opponent)
                        .known_hand
                        .contains(&object.reference)
                );
            }
            assert_eq!(choice.candidates.len(), 2);
            let ineligible = inspected.iter().find(|o| o.id == land).unwrap().reference;
            assert!(!choice.candidates.contains(&ineligible));
            reject(
                &mut game,
                Action::ChooseHandCard {
                    object: Some(ineligible),
                },
            );
            let selected = inspected
                .iter()
                .find(|o| o.card == selected_card)
                .unwrap()
                .reference;
            replay_observed_choice(
                &mut game,
                Action::ChooseHandCard {
                    object: Some(selected),
                },
            );
            settle(&mut game);
            for viewer in [player, opponent] {
                let result = game.observe(viewer);
                let exiled = result
                    .objects
                    .iter()
                    .find(|o| o.id == selected.card)
                    .unwrap();
                assert_eq!(exiled.zone, Zone::Exile);
                assert_eq!(exiled.card, selected_card);
                assert_ne!(exiled.reference, selected);
                assert_eq!(result.players[opponent.index()].hand_count, 2);
                assert_eq!(result.players[loser.index()].life, 19);
                assert_eq!(result.players[loser.other().index()].life, 20);
            }
        }
    }
}
