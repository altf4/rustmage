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

#[test]
fn bulk_hand_and_graveyard_exile_reveals_the_whole_hand() {
    const EXILE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            })),
            &[Instruction::RevealTargetHandExileHandAndGraveyardExceptKinds(1 | 2)],
        ),
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(card, &EXILE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let zones = [Zone::Hand, Zone::Graveyard];
    let mut exile = Vec::new();
    let mut keep = Vec::new();
    for zone in zones {
        exile.push(put(&mut game, opponent, "Shock", zone));
        exile.push(put(&mut game, opponent, "Short Bow", zone));
        keep.push((put(&mut game, opponent, "Forest", zone), zone));
        keep.push((put(&mut game, opponent, "Llanowar Elves", zone), zone));
    }
    let unrelated = put(&mut game, player, "Shock", Zone::Graveyard);
    let spell = spawn(&mut game, player, card, Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(opponent)));
    settle(&mut game);

    for id in exile {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    for (id, zone) in keep {
        assert_eq!(game.object_view(id).zone, zone);
        if zone == Zone::Hand {
            assert!(
                game.observe(player)
                    .known_hand
                    .contains(&game.object_ref(id))
            );
        }
    }
    assert_eq!(game.object_view(unrelated).zone, Zone::Graveyard);
}

#[test]
fn matching_creature_exile_uses_its_frozen_controller_across_zones() {
    const EXILE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: 2,
            })),
            &[Instruction::ExileTargetCreatureAndMatchingCardsFromController],
        ),
        ..CardRules::EMPTY
    };
    let spell_card = Card::Shock;
    let _rules = fixture_rules::activate(&[(spell_card, &EXILE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let target = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    game.change_controller(game.object_ref(target), opponent);
    let peer = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
    let copied = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.set_copy_recipe(game.object_ref(copied), CopyRecipe::new(Card::GrizzlyBears));
    let enemy_hand = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Hand);
    let enemy_grave = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Graveyard);
    let enemy_other = put(&mut game, opponent, "Bear Cub", Zone::Hand);
    let own_match = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let own_hand = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    let library_match = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Library);

    let spell = spawn(&mut game, player, spell_card, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut vanished = game.clone();
    vanished.move_object(target, Zone::Exile);
    settle(&mut vanished);
    assert_eq!(vanished.object_view(peer).zone, Zone::Battlefield);
    assert_eq!(vanished.object_view(enemy_hand).zone, Zone::Hand);
    assert!(
        !vanished
            .observe(player)
            .known_hand
            .contains(&vanished.object_ref(enemy_other))
    );

    settle(&mut game);
    for id in [target, peer, copied, enemy_hand, enemy_grave] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(own_match).zone, Zone::Battlefield);
    assert_eq!(game.object_view(own_hand).zone, Zone::Hand);
    assert_eq!(game.object_view(library_match).zone, Zone::Library);
    assert_eq!(game.object_view(enemy_other).zone, Zone::Hand);
    assert!(
        game.observe(player)
            .known_hand
            .contains(&game.object_ref(enemy_other))
    );
}
