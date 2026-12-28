use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAYER_COHORT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerCohort(Keywords::NONE),
            ability: 0,
            once: false,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    for _ in 0..2 {
        act(game, Action::Pass);
    }
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn repeated_delayed_combat_cohorts_share_one_damage_batch_walk() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &PLAYER_COHORT)]);
    let actor = Player::P0;
    for width in [8, 32] {
        let mut game = scenario(actor);
        game.state.players[actor.index()].mana = [64; 6];
        game.state.players[actor.other().index()].life = 160;
        for _ in 0..width {
            let spell = spawn(&mut game, actor, Card::Shock, Zone::Hand);
            cast(&mut game, spell, None);
            settle(&mut game);
        }
        let attackers: Vec<_> = (0..width)
            .map(|_| put(&mut game, actor, "Grizzly Bears", Zone::Battlefield))
            .collect();
        Game::take_combat_cohort_damage_rows();
        declare(&mut game, &attackers);
        let expected_life = 20 + width as i128;
        for _ in 0..(4 * width + 16) {
            if game.state.players[actor.index()].life == expected_life {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass | Action::FinishBlockers | Action::PutTrigger { .. }
                )
            });
        }
        assert_eq!(game.state.players[actor.index()].life, expected_life);
        assert_eq!(
            game.state.players[actor.other().index()].life,
            160 - 2 * width as i128
        );
        assert_eq!(Game::take_combat_cohort_damage_rows(), width);
    }
}

const VAMPIRE_TOKEN: Card = Card::from_catalogue_id(5575);
const NONTOKEN_ATTACK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledNontokenCreatureTypeAttackDeclaration(
            CreatureType::printed("Vampire"),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensScaled {
            token: VAMPIRE_TOKEN,
            amount: AmountValue::Fixed(1),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn nontoken_live_subtypes_qualify_once_per_committed_attack_declaration() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &NONTOKEN_ATTACK)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let source = spawn(&mut game, actor, Card::HillGiant, Zone::Battlefield);
    let token = spawn(&mut game, actor, VAMPIRE_TOKEN, Zone::Battlefield);
    let vampire = put(&mut game, actor, "Legion Conquistador", Zone::Battlefield);
    let changeling = put(&mut game, actor, "Universal Automaton", Zone::Battlefield);
    let unrelated = put(&mut game, actor, "Grizzly Bears", Zone::Battlefield);

    let mut token_only = game.clone();
    declare(&mut token_only, &[token, unrelated]);
    assert!(token_only.state.stack.is_empty());

    declare(&mut game, &[token, unrelated, vampire, changeling]);
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(
        game.observe(actor)
            .objects
            .iter()
            .filter(|row| row.zone == Zone::Battlefield && row.card == VAMPIRE_TOKEN)
            .count(),
        2
    );
}

const COUNTER_EVASION: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCreaturesWithPlusOneCountersCannotBeBlocked],
    }],
    ..CardRules::EMPTY
};

#[test]
fn counter_evasion_is_a_live_source_rule_and_qualifies_the_width_once_per_visit() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COUNTER_EVASION)]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let sources: Vec<_> = (0..24)
        .map(|_| {
            let source = spawn(&mut game, attacker, Card::HillGiant, Zone::Battlefield);
            game.object_ref(source)
        })
        .collect();
    for _ in 0..48 {
        put(
            &mut game,
            attacker,
            "Knight of Dusk's Shadow",
            Zone::Battlefield,
        );
    }
    let plus = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let shield = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(plus, CounterKind::PlusOne, 1);
    game.add_counter(shield, CounterKind::Shield, 1);
    let plus_ref = game.object_ref(plus);
    game.remove_abilities_exact(
        &[plus_ref],
        plus_ref,
        attacker,
        AnimationDuration::EndOfTurn,
    );
    let blockers: Vec<_> = (0..28)
        .map(|_| put(&mut game, defender, "Grizzly Bears", Zone::Battlefield))
        .collect();

    declare(&mut game, &[plus, shield]);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    Game::take_static_block_rule_rows();
    let offered = game.legal_actions();
    assert_eq!(Game::take_static_block_rule_rows(), 24 + 48);
    for blocker in blockers {
        assert!(!offered.contains(&Action::Block {
            attacker: plus,
            blocker
        }));
        assert!(offered.contains(&Action::Block {
            attacker: shield,
            blocker
        }));
    }
    game.remove_abilities_exact(&sources, plus_ref, attacker, AnimationDuration::EndOfTurn);
    assert!(
        game.legal_actions().iter().any(|action| {
            matches!(action, Action::Block { attacker, .. } if *attacker == plus)
        })
    );
    choose(
        &mut game,
        |action| matches!(action, Action::Block { attacker, .. } if *attacker == plus),
    );
}

const COMBAT_DAMAGE_BY_TOUGHNESS: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::CombatOpponentOfSource,
        })),
        program: &[Instruction::DamageScaled(AmountValue::SourceToughness)],
        cycling: false,
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn combat_opponent_uses_live_or_last_battlefield_toughness_with_the_exact_relationship() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COMBAT_DAMAGE_BY_TOUGHNESS)]);
    for source_attacks in [false, true] {
        let active = Player::P0;
        let actor = if source_attacks {
            active
        } else {
            active.other()
        };
        let mut game = scenario(active);
        let source = spawn(&mut game, actor, Card::HillGiant, Zone::Battlefield);
        let lands = [
            put(&mut game, actor, "Plains", Zone::Battlefield),
            put(&mut game, actor, "Plains", Zone::Battlefield),
        ];
        if source_attacks {
            // A real attacking source with vigilance can still pay its tap cost.
            game.state.objects[source as usize].gained_keywords = Keywords::VIGILANCE;
        }
        let target = put(
            &mut game,
            actor.other(),
            "Colossal Dreadmaw",
            Zone::Battlefield,
        );
        let unrelated = put(&mut game, actor.other(), "Grizzly Bears", Zone::Battlefield);
        let (attacker, blocker) = if source_attacks {
            (source, target)
        } else {
            (target, source)
        };
        declare(&mut game, &[attacker]);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Block { blocker, attacker });
        act(&mut game, Action::FinishBlockers);
        if game.actor() != Some(actor) {
            act(&mut game, Action::Pass);
        }
        for land in lands {
            choose(
                &mut game,
                |action| matches!(action, Action::ActivateMana { card, .. } if *card == land),
            );
        }
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(unrelated),
            },
        );
        let choose = Action::ChooseTarget {
            target: Target::Card(target),
        };
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|offered| *offered == choose)
            .unwrap();
        indexed.apply_index(actor, game.revision(), index).unwrap();
        act(&mut game, choose);
        assert_eq!(game.snapshot(), indexed.snapshot());
        pay(&mut game);
        assert!(game.object_view(source).tapped);
        game.add_counter(source, CounterKind::PlusOne, 2);

        let mut live = game.clone();
        settle(&mut live);
        assert_eq!(live.object_view(target).damage, 5);

        let mut no_relationship = game.clone();
        no_relationship.remove_from_combat(source, game.object_ref(source));
        no_relationship.move_object(source, Zone::Graveyard);
        settle(&mut no_relationship);
        assert_eq!(no_relationship.object_view(target).damage, 0);

        game.move_object(source, Zone::Graveyard);
        let mut stale_target = game.clone();
        stale_target.move_object(target, Zone::Exile);
        stale_target.move_object(target, Zone::Battlefield);
        settle(&mut stale_target);
        assert_eq!(stale_target.object_view(target).damage, 0);
        settle(&mut game);
        assert_eq!(game.object_view(target).damage, 5);
    }
}
