//! End-of-combat qualification and exact last-known source counters.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const DRAGSTER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::SourceDeclaredAttackOrBlockThisCombat,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::Any,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::Velocity, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Velocity),
                minimum: 2,
                skip: 2,
            },
            Instruction::SacrificeSource,
            Instruction::draw(2),
        ],
    }],
    ..CardRules::EMPTY
};

const MORE_COMBAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalCombatsAfterCurrentMain(1)],
    ),
    ..CardRules::EMPTY
};

fn reach(game: &mut Game, condition: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if condition(game) {
            return;
        }
        match &game.state.pending {
            Pending::Priority => act(game, Action::Pass),
            Pending::Damage => {
                let range = game.damage_assignment_range().unwrap();
                act(
                    game,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            other => panic!("unexpected combat checkpoint {other:?}"),
        }
    }
    panic!("end-of-combat checkpoint not reached");
}

fn finish_combat(game: &mut Game, attacker: CardId, blocker: Option<CardId>) {
    reach(game, |g| g.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    reach(game, |g| g.state.pending == Pending::Blockers);
    if let Some(blocker) = blocker {
        act(game, Action::Block { attacker, blocker });
    }
    act(game, Action::FinishBlockers);
    reach(game, |g| {
        g.state.pending == Pending::Priority && g.state.step == Step::EndCombat
    });
}

fn velocity(game: &Game, card: CardId) -> u64 {
    game.object_view(card).counters.get(CounterKind::Velocity)
}

#[test]
fn a_declared_block_qualifies_only_its_own_combat_even_on_an_opponents_turn() {
    let attacker = Player::P0;
    let defender = attacker.other();
    let definition = Card::from_name("Hill Giant").unwrap();
    let schedule = Card::from_name("Divination").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &DRAGSTER), (schedule, &MORE_COMBAT)]);
    let mut game = scenario(attacker);
    let first = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, attacker, "Runeclaw Bear", Zone::Battlefield);
    let blocker = spawn(&mut game, defender, definition, Zone::Battlefield);
    let schedule = spawn(&mut game, attacker, schedule, Zone::Hand);
    cast(&mut game, schedule, None);
    settle(&mut game);

    finish_combat(&mut game, first, Some(blocker));
    settle(&mut game);
    assert_eq!(velocity(&game, blocker), 1);
    finish_combat(&mut game, other, None);
    assert!(game.state.stack.is_empty());
    assert_eq!(velocity(&game, blocker), 1);
}

#[test]
fn end_of_combat_counts_departed_declarations_but_not_entering_attackers() {
    const LEADER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        keywords: Keywords::VIGILANCE,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::SourceDeclaredAttackWithOthersThisCombat(2),
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::EndCombat,
                    relation: CastRelation::Any,
                },
            },
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LEADER),
        (Card::Divination, &MORE_COMBAT),
    ]);
    let player = Player::P0;
    for declare_third in [false, true] {
        let mut game = scenario(player);
        let leader = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let adeline = put(
            &mut game,
            player,
            "Adeline, Resplendent Cathar",
            Zone::Battlefield,
        );
        let third = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let extra_combat = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, extra_combat, None);
        settle(&mut game);

        reach(&mut game, |g| g.state.pending == Pending::Attackers);
        for card in [leader, adeline] {
            act(&mut game, Action::Attack { card });
        }
        if declare_third {
            act(&mut game, Action::Attack { card: third });
        }
        act(&mut game, Action::FinishAttackers);
        game.move_object(third, Zone::Hand);
        reach(&mut game, |g| g.state.pending == Pending::Blockers);
        assert_eq!(game.state.attackers.len(), 3);
        act(&mut game, Action::FinishBlockers);
        reach(&mut game, |g| g.state.step == Step::EndCombat);
        assert_eq!(game.state.stack.len(), usize::from(declare_third));
        settle(&mut game);
        let life = STARTING_LIFE + i128::from(declare_third);
        assert_eq!(game.state.players[player.index()].life, life);

        finish_combat(&mut game, leader, None);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.state.players[player.index()].life, life);
    }
}

#[test]
fn a_departing_source_uses_its_exact_last_velocity_and_draws_without_a_sacrifice() {
    let attacker = Player::P0;
    let defender = attacker.other();
    let definition = Card::from_name("Hill Giant").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &DRAGSTER)]);
    for count in [1, 2] {
        let mut game = scenario(attacker);
        let attacking = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
        let blocker = spawn(&mut game, defender, definition, Zone::Battlefield);
        let bounce = put(&mut game, attacker, "Unsummon", Zone::Hand);
        let land = put(&mut game, attacker, "Island", Zone::Battlefield);
        game.add_counter(blocker, CounterKind::Velocity, count);
        finish_combat(&mut game, attacking, Some(blocker));
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(velocity(&game, blocker), count);
        choose(
            &mut game,
            |action| matches!(action, Action::TapMana { card, .. } if *card == land),
        );
        cast(&mut game, bounce, Some(Target::Card(blocker)));
        settle(&mut game);
        assert_eq!(game.object_view(blocker).zone, Zone::Hand);
        assert_eq!(
            game.state.players[defender.index()].cards_drawn_this_turn,
            if count == 2 { 2 } else { 0 }
        );
    }
}

const TWO_BLOCKS: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(1))],
    }],
    ..CardRules::EMPTY
};

const REMOVE_BLOCKER_AND_GRANT_TRAMPLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Blocking,
        })),
        &[
            Instruction::DESTROY,
            Instruction::GrantTrampleToCreaturesBlockedByTarget,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn blocker_spell_grants_trample_to_exact_declared_attackers_after_one_leaves_combat() {
    let multi_blocker = Card::from_name("Serra Angel").unwrap();
    let spell = Card::from_name("Lightning Strike").unwrap();
    let _fixture = fixture_rules::activate(&[
        (multi_blocker, &TWO_BLOCKS),
        (spell, &REMOVE_BLOCKER_AND_GRANT_TRAMPLE),
    ]);
    for active in [Player::P0, Player::P1] {
        let defender = active.other();
        let mut game = scenario(active);
        let still_attacking = put(&mut game, active, "Hill Giant", Zone::Battlefield);
        let leaves_combat = put(&mut game, active, "Grizzly Bears", Zone::Battlefield);
        let unrelated = put(&mut game, active, "Runeclaw Bear", Zone::Battlefield);
        let blocker = spawn(&mut game, defender, multi_blocker, Zone::Battlefield);
        let unrelated_blocker = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        let labyrinth = put(&mut game, active, "Labyrinth of Skophos", Zone::Battlefield);
        let forests = [(); 4].map(|_| put(&mut game, active, "Forest", Zone::Battlefield));
        let mountain = put(&mut game, active, "Mountain", Zone::Battlefield);
        let plains = put(&mut game, active, "Plains", Zone::Battlefield);
        let island = put(&mut game, active, "Island", Zone::Battlefield);
        let bounce = put(&mut game, active, "Unsummon", Zone::Hand);
        let spell = spawn(&mut game, active, spell, Zone::Hand);

        reach(&mut game, |g| g.state.pending == Pending::Attackers);
        for card in [still_attacking, leaves_combat, unrelated] {
            act(&mut game, Action::Attack { card });
        }
        act(&mut game, Action::FinishAttackers);
        reach(&mut game, |g| g.state.pending == Pending::Blockers);
        for attacker in [still_attacking, leaves_combat] {
            act(&mut game, Action::Block { blocker, attacker });
        }
        act(
            &mut game,
            Action::Block {
                blocker: unrelated_blocker,
                attacker: unrelated,
            },
        );
        let finish = Action::FinishBlockers;
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == finish)
            .unwrap();
        let pending = game.snapshot();
        let mut restored = game.clone();
        restored
            .apply_index(defender, game.revision(), index)
            .unwrap();
        act(&mut game, finish.clone());
        assert_eq!(game.snapshot(), restored.snapshot());
        restored.restore(&pending).unwrap();
        act(&mut restored, finish);
        assert_eq!(game.snapshot(), restored.snapshot());
        game = restored;

        for forest in forests {
            choose(
                &mut game,
                |action| matches!(action, Action::TapMana { card, .. } if *card == forest),
            );
        }
        act(
            &mut game,
            Action::AnnounceActivate {
                card: labyrinth,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(leaves_combat),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert!(game.on_battlefield(leaves_combat));
        assert!(!game.state.attackers.iter().any(|a| a.card == leaves_combat));
        assert_eq!(game.state.blocks.len(), 2);
        for land in [mountain, plains] {
            choose(
                &mut game,
                |action| matches!(action, Action::TapMana { card, .. } if *card == land),
            );
        }

        let mut indestructible = game.clone();
        indestructible.state.objects[blocker as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        cast(&mut indestructible, spell, Some(Target::Card(blocker)));
        settle(&mut indestructible);
        assert!(indestructible.on_battlefield(blocker));
        assert!(
            indestructible
                .keywords(leaves_combat)
                .contains(Keywords::TRAMPLE)
        );

        let mut stale = game.clone();
        cast(&mut stale, spell, Some(Target::Card(blocker)));
        choose(
            &mut stale,
            |action| matches!(action, Action::TapMana { card, .. } if *card == island),
        );
        cast(&mut stale, bounce, Some(Target::Card(blocker)));
        settle(&mut stale);
        assert_eq!(stale.object_view(blocker).zone, Zone::Hand);
        assert!(!stale.keywords(leaves_combat).contains(Keywords::TRAMPLE));

        cast(&mut game, spell, Some(Target::Card(blocker)));
        settle(&mut game);
        assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
        assert!(game.keywords(leaves_combat).contains(Keywords::TRAMPLE));
        assert!(game.keywords(still_attacking).contains(Keywords::TRAMPLE));
        assert!(!game.keywords(unrelated).contains(Keywords::TRAMPLE));
        assert!(
            game.state
                .attackers
                .iter()
                .any(|a| a.card == still_attacking && a.blocked)
        );
        reach(&mut game, |g| g.state.step == Step::EndCombat);
        assert_eq!(game.state.players[defender.index()].life, 17);
    }
}

#[test]
fn an_empty_hand_in_either_seat_allows_the_restricted_creature_to_attack_and_block() {
    const PROTOTYPE: CardRules = CardRules {
        effect: Effect::Creature(5, 5),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CombatRestriction(
                CombatRestriction {
                    subject: Subject::Source,
                    attack: true,
                    block: true,
                    unless: Some(StepGuard::EitherHandEmpty),
                },
            )],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROTOTYPE)]);
    for (active, active_hand, defending_hand) in [
        (Player::P0, true, false),
        (Player::P1, false, true),
        (Player::P0, true, true),
    ] {
        let defender = active.other();
        let mut game = scenario(active);
        let restricted_attacker = spawn(&mut game, active, Card::HillGiant, Zone::Battlefield);
        let ordinary_attacker = put(&mut game, active, "Grizzly Bears", Zone::Battlefield);
        let restricted_blocker = spawn(&mut game, defender, Card::HillGiant, Zone::Battlefield);
        put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
        if active_hand {
            put(&mut game, active, "Mountain", Zone::Hand);
        }
        if defending_hand {
            put(&mut game, defender, "Swamp", Zone::Hand);
        }
        let permitted = !active_hand || !defending_hand;
        reach(&mut game, |g| g.state.pending == Pending::Attackers);
        let attack = Action::Attack {
            card: restricted_attacker,
        };
        assert_eq!(game.legal_actions().contains(&attack), permitted);
        act(
            &mut game,
            Action::Attack {
                card: ordinary_attacker,
            },
        );
        act(&mut game, Action::FinishAttackers);
        reach(&mut game, |g| g.state.pending == Pending::Blockers);
        let block = Action::Block {
            attacker: ordinary_attacker,
            blocker: restricted_blocker,
        };
        assert_eq!(game.legal_actions().contains(&block), permitted);
        if permitted {
            act(&mut game, block);
        } else {
            reject(&mut game, block);
        }
    }
}
