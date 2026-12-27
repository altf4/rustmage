//! Shared Dominaria black and red rules.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const LOSS_PROTECTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantLoseGame],
    }],
    ..CardRules::EMPTY
};

const BOTH_RESTRICTIONS: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantLoseGameAndOpponentsCantWin],
    }],
    ..LOSS_PROTECTION
};

const WINNING_SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::WinGame]),
    ..CardRules::EMPTY
};

#[test]
fn loss_protection_allows_an_opponents_direct_win() {
    let both = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &LOSS_PROTECTION),
        (both, &BOTH_RESTRICTIONS),
        (Card::Shock, &WINNING_SPELL),
    ]);
    for winner in [Player::P0, Player::P1] {
        for (provider, permits_win) in [(Card::HillGiant, true), (both, false)] {
            let protected = winner.other();
            let mut game = scenario(winner);
            spawn(&mut game, protected, provider, Zone::Battlefield);
            game.state.players[protected.index()].life = 0;
            game.state_based_actions();
            assert_eq!(game.outcome(), None);
            let spell = spawn(&mut game, winner, Card::Shock, Zone::Hand);
            cast(&mut game, spell, None);
            settle(&mut game);
            assert_eq!(
                game.outcome(),
                permits_win.then_some(Outcome::Winner(winner))
            );
        }
    }
}

#[test]
fn loss_protection_applies_to_the_live_controller_and_actual_loss_event() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LOSS_PROTECTION)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);

    assert_eq!(game.allowed_game_losses([true, true]), [true, false],);

    let mut changed_control = game.clone();
    changed_control.change_controller(changed_control.object_ref(source), opponent);
    assert_eq!(
        changed_control.allowed_game_losses([true, true]),
        [false, true],
    );

    game.state.players[player.index()].poison_counters = 10;
    game.state_based_actions();
    assert_eq!(game.outcome(), None);
    game.move_object(source, Zone::Exile);
    game.state_based_actions();
    assert_eq!(game.outcome(), Some(Outcome::Winner(opponent)));
}

const MASTERY: CardRules = CardRules {
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LifeLost {
                relation: CastRelation::You,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileOwnCardsOrControlledPermanentsRepeated(
                AmountValue::LifeEventAmount,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseGame(PlayerSet::Controller)],
        },
    ],
    ..LOSS_PROTECTION
};

#[test]
fn mandatory_mixed_exile_moves_each_pick_and_keeps_unpicked_hands_private() {
    const LOSS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::LoseLife(PlayerSet::Controller, 3)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MASTERY), (Card::Shock, &LOSS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let mastery = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let permanent = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        game.change_controller(game.object_ref(permanent), player);
        let own_hand = put(&mut game, player, "Island", Zone::Hand);
        let hidden = put(&mut game, opponent, "Forest", Zone::Hand);
        let foreign_graveyard = put(&mut game, opponent, "Mountain", Zone::Graveyard);
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let references = [permanent, own_hand, spell].map(|id| game.object_ref(id));

        cast(&mut game, spell, None);
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.actor(), Some(player));
        assert_eq!(game.state.players[player.index()].life, 17);
        // The spell incarnation observed before casting must stay invalid.
        reject(
            &mut game,
            Action::ChooseEffectObject {
                object: references[2],
            },
        );
        reject(&mut game, Action::DeclineEffectPayment);
        for id in [hidden, foreign_graveyard] {
            let object = game.object_ref(id);
            reject(&mut game, Action::ChooseEffectObject { object });
        }
        let own = game.observe(player).effect_choice.unwrap();
        let other = game.observe(opponent).effect_choice.unwrap();
        assert_eq!(own.amount, 3);
        assert!(own.candidates.contains(&references[1]));
        assert!(!other.candidates.contains(&references[1]));
        assert!(other.candidates.contains(&references[0]));
        assert!(other.candidates.contains(&game.object_ref(spell)));

        let mut doomed = game.clone();
        for id in [own_hand, spell, mastery] {
            let object = doomed.object_ref(id);
            act(&mut doomed, Action::ChooseEffectObject { object });
        }
        settle(&mut doomed);
        assert_eq!(doomed.outcome(), Some(Outcome::Winner(opponent)));

        for id in [permanent, own_hand, spell] {
            let object = game.object_ref(id);
            act(&mut game, Action::ChooseEffectObject { object });
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(game.object_view(mastery).zone, Zone::Battlefield);
        assert_eq!(game.object_view(foreign_graveyard).zone, Zone::Graveyard);
        assert_eq!(game.object_view(hidden).zone, Zone::Hand);
        assert_eq!(game.outcome(), None);
    }
}

#[test]
fn mandatory_mixed_exile_stops_at_exhaustion_even_for_a_large_life_loss() {
    const LOSS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::LoseLife(PlayerSet::Controller, u16::MAX)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MASTERY), (Card::Shock, &LOSS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let mastery = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    for id in [mastery, spell] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseEffectObject { object });
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.outcome(), Some(Outcome::Winner(player.other())));
}
