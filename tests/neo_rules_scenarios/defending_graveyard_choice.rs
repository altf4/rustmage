//! A defending player chooses a card from the attack trigger controller's graveyard.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnControllerGraveyardToHandRememberManaValue(
                    SearchFilter::Nonland,
                ),
                players: PlayerSet::EventPlayer,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::GrowScaled {
                subject: Subject::Source,
                amount: AmountValue::RememberedCount,
                power: 1,
                toughness: 0,
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn defender_returns_a_nonland_and_the_original_attacker_gets_its_mana_value() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACKER)]);
    for attacker in [Player::P0, Player::P1] {
        let defender = attacker.other();
        let mut game = scenario(attacker);
        let source = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
        let first = put(&mut game, attacker, "Hill Giant", Zone::Graveyard);
        let second = put(&mut game, attacker, "Opt", Zone::Graveyard);
        let land = put(&mut game, attacker, "Island", Zone::Graveyard);
        let foreign = put(&mut game, defender, "Hill Giant", Zone::Graveyard);
        let walker = put(
            &mut game,
            defender,
            "Oko, the Ringleader",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 6);
        game.begin_step(Step::BeginCombat);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let reference = game.object_ref(walker);
        act(
            &mut game,
            Action::AttackPlaneswalker {
                card: source,
                defender: reference,
            },
        );
        act(&mut game, Action::FinishAttackers);
        game.move_object(walker, Zone::Exile);
        let trigger = game.snapshot();
        for (card, power) in [(first, 6), (second, 3)] {
            game.restore(&trigger).unwrap();
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_eq!(game.actor(), Some(defender));
            let select = |game: &Game, card| Action::SelectGraveyardReturn {
                object: game.object_ref(card),
            };
            for illegal in [land, foreign] {
                let action = select(&game, illegal);
                reject(&mut game, action);
            }
            reject(&mut game, Action::DeclineEffectPayment);
            let action = select(&game, card);
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(defender, indexed.revision(), index)
                .unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            assert_eq!(game.object_view(card).zone, Zone::Hand);
            assert_eq!(stats(&game, source), (power, 2));
            game.finish_cleanup();
            assert_eq!(stats(&game, source), (2, 2));
        }
        game.restore(&trigger).unwrap();
        game.move_object(source, Zone::Exile);
        game.move_object(source, Zone::Battlefield);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let action = Action::SelectGraveyardReturn {
            object: game.object_ref(first),
        };
        act(&mut game, action);
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        assert_eq!(stats(&game, source), (2, 2));
        game.restore(&trigger).unwrap();
        game.move_object(first, Zone::Exile);
        game.move_object(second, Zone::Exile);
        settle(&mut game);
        assert_eq!(stats(&game, source), (2, 2));
    }
}

const COUNTS_DEFENDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowScaled {
            subject: Subject::Source,
            amount: AmountValue::EventPlayerStat(StatValue::Count(CountFilter {
                zone: CountZone::Graveyard,
                relation: 0,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: true,
            })),
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn defender_controlled_copy_counts_the_original_defenders_graveyard_at_each_resolution() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COUNTS_DEFENDER)]);
    let attacker = Player::P1;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let source = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, attacker, "Hill Giant", Zone::Graveyard);
    put(&mut game, defender, "Forest", Zone::Graveyard);
    put(&mut game, defender, "Goblin Piker", Zone::Graveyard);
    let creature = put(&mut game, defender, "Hill Giant", Zone::Graveyard);
    let favor = put(&mut game, defender, "Return the Favor", Zone::Hand);
    game.begin_step(Step::BeginCombat);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    let trigger = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    game.state.players[defender.index()].mana = [0, 0, 0, 2, 0, 1];
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(trigger),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, defender);
    assert_eq!(copy.event_player, Some(defender));
    let both = game.snapshot();
    for remove_between in [false, true] {
        game.restore(&both).unwrap();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(stats(&game, source), (4, 2));
        if remove_between {
            game.move_object(creature, Zone::Exile);
        }
        settle(&mut game);
        assert_eq!(
            stats(&game, source),
            (if remove_between { 5 } else { 6 }, 2)
        );
    }
}
