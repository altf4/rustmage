use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LURKER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeOrDiscardCreature,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

fn enter(game: &mut Game, player: Player) -> CardId {
    let lurker = spawn(game, player, Card::GrizzlyBears, Zone::Hand);
    cast(game, lurker, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.object_view(lurker).zone, Zone::Battlefield);
    assert_eq!(game.state.stack.len(), 1);
    lurker
}

fn payment(game: &mut Game, player: Player) {
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.pending, Pending::EffectChoice { player });
}

#[test]
fn the_controller_can_pay_once_with_a_creature_from_either_zone() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LURKER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let hand_creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    let hand_spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let own_land = spawn(&mut game, player, Card::Forest, Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Yasharn, Implacable Earth",
        Zone::Battlefield,
    );

    let lurker = enter(&mut game, player);
    payment(&mut game, player);
    let discard = Action::Discard {
        card: hand_creature,
    };
    let sacrifice = Action::Sacrifice {
        object: game.object_ref(lurker),
    };
    let decline = Action::DeclineEffectPayment;
    assert_eq!(
        game.legal_actions()
            .iter()
            .filter(|action| **action != Action::Concede)
            .count(),
        3
    );
    assert!(game.legal_actions().contains(&discard));
    assert!(game.legal_actions().contains(&sacrifice));
    assert!(game.legal_actions().contains(&decline));
    reject(&mut game, Action::Discard { card: hand_spell });
    let land = game.object_ref(own_land);
    let enemy = game.object_ref(enemy);
    reject(&mut game, Action::Sacrifice { object: land });
    reject(&mut game, Action::Sacrifice { object: enemy });

    let visible = game.observe(player).effect_choice.unwrap();
    assert!(visible.optional);
    assert_eq!(visible.candidates.len(), 2);
    assert!(game.observe(player.other()).effect_choice.is_none());
    let checkpoint = game.snapshot();
    for (action, moved) in [
        (discard, Some(hand_creature)),
        (sacrifice, Some(lurker)),
        (decline, None),
    ] {
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            if moved.is_some() { 1 } else { 0 }
        );
        assert_eq!(
            game.object_view(hand_creature).zone,
            if moved == Some(hand_creature) {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
        assert_eq!(
            game.object_view(lurker).zone,
            if moved == Some(lurker) {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        game.restore(&checkpoint).unwrap();
    }
}

#[test]
fn a_private_unpayable_choice_and_a_redirected_payment_keep_their_rules() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LURKER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let lurker = enter(&mut game, player);
    game.move_object(lurker, Zone::Graveyard);
    spawn(&mut game, player, Card::Shock, Zone::Hand);
    payment(&mut game, player);
    assert_eq!(
        game.legal_actions(),
        vec![Action::Concede, Action::DeclineEffectPayment]
    );
    assert!(game.observe(player.other()).effect_choice.is_none());
    act(&mut game, Action::DeclineEffectPayment);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    for from_hand in [true, false] {
        let mut game = scenario(player);
        put(
            &mut game,
            player.other(),
            "Rest in Peace",
            Zone::Battlefield,
        );
        let hand_creature = put(&mut game, player, "Bear Cub", Zone::Hand);
        let lurker = enter(&mut game, player);
        payment(&mut game, player);
        let (card, action) = if from_hand {
            (
                hand_creature,
                Action::Discard {
                    card: hand_creature,
                },
            )
        } else {
            (
                lurker,
                Action::Sacrifice {
                    object: game.object_ref(lurker),
                },
            )
        };
        act(&mut game, action);
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    }
}
