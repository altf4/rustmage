//! Reveal the full hand, then choose across two zones before committing either exile.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[Instruction::ExileFromRevealedHandAndGraveyard { kinds: 1 | 16 }],
    ),
    ..CardRules::EMPTY
};

fn select(game: &Game, card: CardId) -> Action {
    Action::ChooseHandCard {
        object: Some(game.object_ref(card)),
    }
}

#[test]
fn consecutive_mandatory_choices_leave_both_cards_in_place_until_the_exile_event() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &EXILE)]);
    for player in [Player::P0, Player::P1] {
        let victim = player.other();
        for hand_match in [true, false] {
            for grave_match in [true, false] {
                let mut game = scenario(player);
                let spell = put(&mut game, player, "Divination", Zone::Hand);
                let decoy = put(&mut game, victim, "Mountain", Zone::Hand);
                let own = put(&mut game, player, "Short Bow", Zone::Graveyard);
                let hand = hand_match.then(|| put(&mut game, victim, "Short Bow", Zone::Hand));
                let grave =
                    grave_match.then(|| put(&mut game, victim, "Grizzly Bears", Zone::Graveyard));
                assert!(!game.observe(player).objects.iter().any(|v| v.id == decoy));
                cast(&mut game, spell, Some(Target::Player(victim)));
                act(&mut game, Action::Pass);
                act(&mut game, Action::Pass);
                assert!(
                    game.observe(player)
                        .known_hand
                        .contains(&game.object_ref(decoy))
                );
                if let Some(hand) = hand {
                    reject(&mut game, Action::ChooseHandCard { object: None });
                    let wrong = select(&game, decoy);
                    reject(&mut game, wrong);
                    let action = select(&game, hand);
                    let before = game.snapshot();
                    let index = game
                        .legal_actions()
                        .iter()
                        .position(|a| *a == action)
                        .unwrap();
                    let mut indexed = game.clone();
                    indexed.apply_index(player, game.revision(), index).unwrap();
                    act(&mut game, action);
                    assert_eq!(game.snapshot(), indexed.snapshot());
                    indexed.restore(&before).unwrap();
                    assert_eq!(indexed.snapshot(), before);
                }
                if let Some(grave) = grave {
                    if let Some(hand) = hand {
                        assert_eq!(game.object_view(hand).zone, Zone::Hand);
                        assert_eq!(
                            game.observe(victim).hand_choice.unwrap().selected,
                            [game.object_ref(hand)]
                        );
                    }
                    assert_eq!(game.object_view(grave).zone, Zone::Graveyard);
                    reject(&mut game, Action::ChooseHandCard { object: None });
                    let wrong = select(&game, own);
                    reject(&mut game, wrong);
                    let action = select(&game, grave);
                    act(&mut game, action);
                }
                settle(&mut game);
                for id in hand.into_iter().chain(grave) {
                    assert_eq!(game.object_view(id).zone, Zone::Exile);
                }
                assert_eq!(game.object_view(own).zone, Zone::Graveyard);
                assert!(
                    game.observe(player)
                        .known_hand
                        .contains(&game.object_ref(decoy))
                );
                assert_eq!(
                    game.state.players[victim.index()].cards_discarded_this_turn,
                    0
                );
            }
        }
    }
}
