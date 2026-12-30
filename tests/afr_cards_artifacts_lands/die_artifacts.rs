use crate::support::*;
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn roll(game: &mut Game, source: CardId, seed: u64) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    game.state.rng = Rng(seed);
    pass_pair(game);
}

#[test]
fn deck_random_return_uses_the_owned_stream_and_discards_or_draws_in_the_other_bands() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let deck = put(
            &mut game,
            player,
            "The Deck of Many Things",
            Zone::Battlefield,
        );
        let cards =
            ["Opt", "Forest", "Bear Cub"].map(|name| put(&mut game, player, name, Zone::Graveyard));
        let other = put(&mut game, player.other(), "Shock", Zone::Graveyard);
        let mut draw = game.clone();
        roll(&mut draw, deck, 4); // 19
        assert_eq!(draw.hand_count(player), 2);
        assert_eq!(draw.object_view(cards[0]).zone, Zone::Graveyard);
        let mut discard = game.clone();
        let hand = (0..9)
            .map(|_| put(&mut discard, player, "Forest", Zone::Hand))
            .collect::<Vec<_>>();
        roll(&mut discard, deck, 7); // 8 - 9
        for &card in hand.iter().rev() {
            act(&mut discard, Action::Discard { card });
        }
        assert!(
            hand.iter()
                .all(|&id| discard.object_view(id).zone == Zone::Graveyard)
        );
        assert_eq!(discard.hand_count(player), 0);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: deck,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        assert!(game.object_view(deck).tapped);
        game.state.rng = Rng(7);
        act(&mut game, Action::Pass);
        let snapshot = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(game.actor().unwrap(), revision, index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(cards[0]).zone, Zone::Hand);
        assert!(
            cards[1..]
                .iter()
                .all(|&id| game.object_view(id).zone == Zone::Graveyard)
        );
        assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    }
}

#[test]
fn deck_requires_a_creature_from_either_graveyard_and_its_delayed_death_uses_the_owner() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let deck = put(
            &mut game,
            player,
            "The Deck of Many Things",
            Zone::Battlefield,
        );
        let forbidden = put(&mut game, player, "Opt", Zone::Graveyard);
        let mut empty = game.clone();
        roll(&mut empty, deck, 17);
        assert_eq!(empty.state.pending, Pending::Priority);
        assert!(empty.state.delayed_target_events.is_none());
        let ours = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let theirs = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
        roll(&mut game, deck, 17);
        let seen = game.observe(player.other()).effect_choice.unwrap();
        assert_eq!(
            seen.candidates,
            [game.object_ref(ours), game.object_ref(theirs)]
        );
        assert!(!seen.optional);
        let illegal = game.object_ref(forbidden);
        reject(&mut game, Action::SelectGraveyardReturn { object: illegal });
        reject(&mut game, Action::FinishGraveyardReturn);
        for target in [ours, theirs] {
            let mut chosen = game.clone();
            let expected_owner = chosen.object_view(target).owner;
            let action = Action::SelectGraveyardReturn {
                object: chosen.object_ref(target),
            };
            let before = chosen.snapshot();
            let revision = chosen.revision();
            let index = chosen
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let mut indexed = chosen.clone();
            indexed.apply_index(player, revision, index).unwrap();
            act(&mut chosen, action.clone());
            assert_eq!(chosen.snapshot(), indexed.snapshot());
            indexed.restore(&before).unwrap();
            act(&mut indexed, action);
            assert_eq!(chosen.snapshot(), indexed.snapshot());
            assert_eq!(chosen.object_view(target).controller, player);
            let delayed = chosen
                .observe(player.other())
                .delayed_target_events
                .unwrap();
            assert_eq!(delayed.len(), 1);
            assert_eq!(delayed[0].subject, chosen.object_ref(target));
            assert_eq!(delayed[0].expires_turn, None);
            chosen.move_object(deck, Zone::Exile);
            chosen.expire_turn_delayed_target_events();
            chosen.state.turn += 1;
            let mut blink = chosen.clone();
            blink.move_object(target, Zone::Exile);
            blink.move_object(target, Zone::Battlefield);
            blink.move_object(target, Zone::Graveyard);
            blink.give_priority();
            blink.prepare_triggers();
            assert!(blink.state.delayed_target_events.is_none());
            assert!(blink.state.stack.is_empty() && blink.outcome().is_none());
            chosen.change_controller(chosen.object_ref(target), player.other());
            chosen.move_object(target, Zone::Graveyard);
            chosen.give_priority();
            chosen.prepare_triggers();
            let packet = chosen.state.stack.last().unwrap();
            assert_eq!(packet.controller, player);
            assert_eq!(packet.event_player, Some(expected_owner));
            assert!(chosen.outcome().is_none());
            pass_pair(&mut chosen);
            assert_eq!(
                chosen.outcome(),
                Some(Outcome::Winner(expected_owner.other()))
            );
        }
    }
}

#[test]
fn treasure_chest_makes_an_unrestricted_required_search_and_keeps_the_hand_destination_private() {
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let chest = put(&mut game, player, "Treasure Chest", Zone::Battlefield);
        let artifact = put(&mut game, player, "Short Bow", Zone::Library);
        let spell = put(&mut game, player, "Opt", Zone::Library);
        let foreign = put(&mut game, other, "Combat Courier", Zone::Library);
        roll(&mut game, chest, 17);
        assert_eq!(game.object_view(chest).zone, Zone::Graveyard);
        reject(&mut game, Action::FinishSearch);
        reject(&mut game, Action::ChooseSearch { card: foreign });
        let hidden = game.observe(other);
        assert!(hidden.search_choice.is_none());
        assert!(
            !hidden
                .objects
                .iter()
                .any(|r| [artifact, spell].contains(&r.id))
        );
        for (card, destination) in [
            (spell, SearchDestination::Hand),
            (artifact, SearchDestination::Hand),
            (artifact, SearchDestination::Battlefield),
        ] {
            let mut run = game.clone();
            act(&mut run, Action::ChooseSearch { card });
            act(&mut run, Action::FinishSearch);
            assert!(run.observe(other).search_destination_choice.is_none());
            let choice = run.observe(player).search_destination_choice.unwrap();
            assert_eq!(
                choice.cards.iter().map(|o| o.id).collect::<Vec<_>>(),
                [card]
            );
            assert_eq!(
                choice
                    .destinations
                    .contains(&SearchDestination::Battlefield),
                card == artifact
            );
            if card == spell {
                reject(
                    &mut run,
                    Action::ChooseSearchDestination {
                        destination: SearchDestination::Battlefield,
                    },
                );
            }
            let action = Action::ChooseSearchDestination { destination };
            let checkpoint = run.snapshot();
            let index = run
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let mut indexed = run.clone();
            indexed.apply_index(player, run.revision(), index).unwrap();
            act(&mut run, action.clone());
            assert_eq!(run.snapshot(), indexed.snapshot());
            indexed.restore(&checkpoint).unwrap();
            act(&mut indexed, action);
            assert_eq!(indexed.snapshot(), run.snapshot());
            let seen = run.observe(other);
            assert_eq!(
                run.object_view(card).zone,
                if destination == SearchDestination::Hand {
                    Zone::Hand
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(
                seen.objects.iter().any(|row| row.id == card),
                destination == SearchDestination::Battlefield
            );
            assert!(seen.last_library_reveal.is_none());
            assert_eq!(run.state.players[player.index()].library.len(), 9);
        }
    }
}
