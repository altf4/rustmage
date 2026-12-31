//! Exact combat event packets shared by MKM triggers.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};

const BLOCKED_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlocked,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[],
                effect: BattlefieldGroupEffect::UNTAP,
            },
            Instruction::AdditionalCombat,
        ],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::RequireSubjectBlocked {
            subject: Subject::Source,
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const DEFENDER_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreaturesAttackYouOrPlaneswalkersAtLeast(2),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(3)),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};

const REPLACE_ATTACKER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            Instruction::DESTROY,
            Instruction::CreateTokensAttacking {
                token: Card::from_catalogue_id(5329),
                amount: AmountValue::Fixed(1),
                tapped: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

const ATTACKER_DEALS_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Dragon",
            exclude: false,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::DamageByObject {
            actor: DamageActor::Event(AmountValue::Fixed(2)),
            players: None,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn subtype_attacker_deals_fixed_damage_using_its_live_or_departing_controller() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACKER_DEALS_DAMAGE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let dragon = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let attacker = game.object_ref(dragon);
        start_attackers(&mut game);
        act(&mut game, Action::Attack { card: dragon });
        act(&mut game, Action::Attack { card: other });
        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.state.pending, Pending::Targets { player });
        {
            let trigger = &game.state.announcing.as_ref().unwrap().item;
            assert_eq!(trigger.controller, player);
            assert_eq!(trigger.source.unwrap().id, observer);
            assert_eq!(trigger.event_object.as_ref().unwrap().object, attacker);
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player),
            },
        );
        assert_eq!(game.state.stack.len(), 1);

        for departure in [false, true] {
            let mut branch = game.clone();
            branch.record_control(attacker, opponent, None);
            branch.state.objects[dragon as usize].gained_keywords = Keywords::LIFELINK;
            if departure {
                branch.move_object(dragon, Zone::Graveyard);
                branch.move_object(dragon, Zone::Battlefield);
                assert_ne!(branch.object_ref(dragon), attacker);
                assert_eq!(branch.object_view(dragon).controller, player);
                assert!(!branch.keywords(dragon).contains(Keywords::LIFELINK));
            }
            settle(&mut branch);
            assert_eq!(branch.state.players[player.index()].life, 18);
            assert_eq!(branch.state.players[opponent.index()].life, 22);
            assert!(!branch.object_view(observer).dealt_damage_this_turn);
        }
    }
}

#[test]
fn attack_companion_requires_another_declared_creature_token() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacksWithCreatureToken,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        }],
        ..CardRules::EMPTY
    };
    let token = Card::from_catalogue_id(5329);
    let _rules = fixture_rules::activate(&[(token, &OBSERVER), (Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    for (source_is_token, other_is_token, other_declares) in [
        (true, false, true),
        (true, true, false),
        (true, true, true),
        (false, true, true),
    ] {
        let mut game = scenario(player);
        let source = spawn(
            &mut game,
            player,
            if source_is_token {
                token
            } else {
                Card::GrizzlyBears
            },
            Zone::Battlefield,
        );
        let other = spawn(
            &mut game,
            player,
            if other_is_token {
                token
            } else {
                Card::HillGiant
            },
            Zone::Battlefield,
        );
        let siege = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
        game.add_counter(siege, CounterKind::Defense, 6);
        let defender = game.object_ref(siege);
        game.set_battle_protector(defender, player.other());

        start_attackers(&mut game);
        if !other_declares {
            game.state.attackers.push(AttackDeclaration {
                card: other,
                defender: Some(CombatDefender::Battle(defender)),
                blocked: false,
            });
        }
        act(&mut game, Action::Attack { card: source });
        if other_declares {
            act(
                &mut game,
                Action::AttackBattle {
                    card: other,
                    defender,
                },
            );
        }
        act(&mut game, Action::FinishAttackers);
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut game);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            u64::from(other_is_token && other_declares)
        );
        assert_eq!(
            game.counter_count(other, CounterKind::PlusOne),
            u64::from(source_is_token && other_is_token && other_declares)
        );
    }
}

#[test]
fn attack_bearer_counters_use_live_or_last_known_types_after_attachment_changes() {
    const EQUIPMENT: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::EquippedAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::PutCountersOnAttackBearerAndSharedCreatureTypes {
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Swiftfoot Boots"), &EQUIPMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let equipment = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let bearer = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let giant = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let opponent = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let equipment = game.object_ref(equipment);
    let bearer = game.object_ref(bearer);
    assert!(game.attach_equipment(equipment, bearer));

    let mut entered_attacking = game.clone();
    start_attackers(&mut entered_attacking);
    entered_attacking.state.attackers.push(AttackDeclaration {
        card: bearer.card,
        defender: Some(CombatDefender::Player(player.other())),
        blocked: false,
    });
    act(&mut entered_attacking, Action::Attack { card: elf });
    act(&mut entered_attacking, Action::FinishAttackers);
    assert!(entered_attacking.state.stack.is_empty());

    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: bearer.card });
    let checkpoint = game.snapshot();
    let revision = game.revision();
    let finish = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::FinishAttackers)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, Action::FinishAttackers);
    indexed.apply_index(player, revision, finish).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, Action::FinishAttackers);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let trigger = game.state.stack.last().unwrap();
    assert!(trigger.targets.is_empty());
    assert_eq!(trigger.event_object.as_ref().unwrap().object, bearer);

    for (types, remove_equipment, move_bearer, expected) in [
        (None, false, false, [1, 1, 0]),
        (Some(&["Giant"][..]), true, false, [1, 0, 1]),
        (Some(&["Giant"][..]), false, true, [0, 0, 1]),
        (Some(&[][..]), false, false, [1, 0, 0]),
    ] {
        let mut branch = game.clone();
        assert!(branch.attach_equipment(equipment, branch.object_ref(giant)));
        if let Some(types) = types {
            branch.change_object_form(
                bearer,
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(types),
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                AnimationTypeMode::PreserveCardTypes,
            );
        }
        if remove_equipment {
            branch.move_object(equipment.card, Zone::Exile);
            branch.change_controller(bearer, player.other());
        }
        if move_bearer {
            branch.move_object(bearer.card, Zone::Exile);
            branch.move_object(bearer.card, Zone::Battlefield);
            assert_ne!(branch.object_ref(bearer.card), bearer);
        }
        settle(&mut branch);
        assert_eq!(
            [bearer.card, elf, giant].map(|card| branch.counter_count(card, CounterKind::PlusOne)),
            expected
        );
        assert_eq!(branch.counter_count(opponent, CounterKind::PlusOne), 0);
    }
}

#[test]
fn battle_attack_history_and_trigger_survive_defender_departure_for_the_same_attacker() {
    const ATTACKER: CardRules = CardRules {
        effect: Effect::Creature(2, 4),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacksBattle,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(2)],
        }],
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::INDESTRUCTIBLE)
                    .when(StatValue::SourceAttackedBattleThisTurn),
            )],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ATTACKER)]);
    let player = Player::P0;
    let mut root = scenario(player);
    let attacker = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let source = root.object_ref(attacker);
    let battle = put(&mut root, player, "@fixture/siege-front", Zone::Battlefield);
    root.add_counter(battle, CounterKind::Defense, 5);
    let defender = root.object_ref(battle);
    root.set_battle_protector(defender, player.other());
    start_attackers(&mut root);
    let mut player_hit = root.clone();
    act(&mut player_hit, Action::Attack { card: attacker });
    act(&mut player_hit, Action::FinishAttackers);
    assert!(player_hit.state.stack.is_empty());
    assert!(
        !player_hit
            .keywords(attacker)
            .contains(Keywords::INDESTRUCTIBLE)
    );

    act(
        &mut root,
        Action::AttackBattle {
            card: attacker,
            defender,
        },
    );
    assert!(!root.keywords(attacker).contains(Keywords::INDESTRUCTIBLE));
    let saved = root.snapshot();
    let index = root
        .legal_actions()
        .iter()
        .position(|action| *action == Action::FinishAttackers)
        .unwrap();
    let mut indexed = root.clone();
    indexed.apply_index(player, root.revision(), index).unwrap();
    act(&mut root, Action::FinishAttackers);
    assert_eq!(root.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::FinishAttackers);
    assert_eq!(root.snapshot(), indexed.snapshot());

    assert_eq!(root.state.stack.len(), 1);
    assert!(root.keywords(attacker).contains(Keywords::INDESTRUCTIBLE));
    root.move_object(battle, Zone::Exile);
    assert!(
        root.state
            .attackers
            .iter()
            .any(|attack| attack.card == attacker && attack.defender.is_none())
    );
    settle(&mut root);
    assert_eq!(root.state.players[player.index()].life, 22);
    assert_eq!(root.object_ref(attacker), source);
    assert!(root.keywords(attacker).contains(Keywords::INDESTRUCTIBLE));

    root.state.step = Step::End;
    pass_pair(&mut root);
    assert_eq!(root.object_ref(attacker), source);
    assert!(!root.keywords(attacker).contains(Keywords::INDESTRUCTIBLE));
    indexed.move_object(attacker, Zone::Exile);
    indexed.move_object(attacker, Zone::Battlefield);
    assert_ne!(indexed.object_ref(attacker), source);
    assert!(
        !indexed
            .keywords(attacker)
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn battle_attack_resolution_checks_live_defender_without_losing_attacking_target() {
    const ATTACKER: CardRules = CardRules {
        effect: Effect::Creature(2, 4),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            })),
            program: &[
                Instruction::IfTargetAttackingBattle { skip: 2 },
                Instruction::put_counters(Subject::Targets, CounterKind::Charge, 2),
                Instruction::Skip(1),
                Instruction::gain_life(1),
            ],
        }],
        ..CardRules::EMPTY
    };
    const REMOVE_BATTLE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
                BATTLE_KIND,
                TargetRelation::Any,
            ))),
            &[Instruction::DESTROY],
        ),
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &ATTACKER), (named("Opt"), &REMOVE_BATTLE)]);
    let player = Player::P1;
    let mut root = scenario(player);
    let attacker = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let battle = put(&mut root, player, "@fixture/siege-front", Zone::Battlefield);
    root.add_counter(battle, CounterKind::Defense, 5);
    let defender = root.object_ref(battle);
    root.set_battle_protector(defender, player.other());
    start_attackers(&mut root);
    act(
        &mut root,
        Action::AttackBattle {
            card: attacker,
            defender,
        },
    );
    act(&mut root, Action::FinishAttackers);
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    let mut removed = root.clone();
    settle(&mut root);
    assert_eq!(root.counter_count(attacker, CounterKind::Charge), 2);
    assert_eq!(root.state.players[player.index()].life, 20);

    let answer = put(&mut removed, player.other(), "Opt", Zone::Hand);
    act(&mut removed, Action::Pass);
    cast(&mut removed, answer, Some(Target::Card(battle)));
    settle(&mut removed);
    assert_eq!(removed.object_view(battle).zone, Zone::Graveyard);
    assert!(
        removed
            .state
            .attackers
            .iter()
            .any(|attack| attack.card == attacker && attack.defender.is_none())
    );
    assert_eq!(removed.counter_count(attacker, CounterKind::Charge), 0);
    assert_eq!(removed.state.players[player.index()].life, 21);
}

#[test]
fn printed_and_granted_combat_damage_to_player_or_battle_keep_exact_events() {
    const DAMAGE: TriggeredAbility = TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrBattle,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::DamageEventAmount,
        )],
    };
    const BODY: CardRules = CardRules {
        effect: Effect::Creature(3, 4),
        ..CardRules::EMPTY
    };
    const PRINTED: CardRules = CardRules {
        triggers: &[DAMAGE],
        ..BODY
    };
    const GRANT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
        ),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Granted(
                &TriggerCondition::SourceCombatDamagePlayerOrBattle,
            ),
            ..DAMAGE
        }],
        ..CardRules::EMPTY
    };
    #[derive(Clone, Copy)]
    enum Recipient {
        Player,
        Battle,
        Planeswalker,
    }
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &PRINTED),
        (Card::GrizzlyBears, &BODY),
        (named("Opt"), &GRANT),
    ]);
    let player = Player::P0;
    let defender = player.other();
    for (name, granted) in [("Hill Giant", false), ("Grizzly Bears", true)] {
        for recipient in [
            Recipient::Player,
            Recipient::Battle,
            Recipient::Planeswalker,
        ] {
            let mut game = scenario(player);
            let source = put(&mut game, player, name, Zone::Battlefield);
            let dealer = game.object_ref(source);
            let grantor = granted.then(|| {
                let spell = put(&mut game, defender, "Opt", Zone::Hand);
                act(&mut game, Action::Pass);
                cast(&mut game, spell, Some(Target::Card(source)));
                let grantor = game.object_ref(spell);
                settle(&mut game);
                assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
                grantor
            });
            let attack = match recipient {
                Recipient::Player => Action::Attack { card: source },
                Recipient::Battle => {
                    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
                    game.add_counter(battle, CounterKind::Defense, 2);
                    let battle = game.object_ref(battle);
                    game.set_battle_protector(battle, defender);
                    Action::AttackBattle {
                        card: source,
                        defender: battle,
                    }
                }
                Recipient::Planeswalker => {
                    let walker = put(
                        &mut game,
                        defender,
                        "Ajani, Caller of the Pride",
                        Zone::Battlefield,
                    );
                    game.add_counter(walker, CounterKind::Loyalty, 5);
                    Action::AttackPlaneswalker {
                        card: source,
                        defender: game.object_ref(walker),
                    }
                }
            };
            start_attackers(&mut game);
            act(&mut game, attack.clone());
            act(&mut game, Action::FinishAttackers);
            pass_pair(&mut game);
            act(&mut game, Action::FinishBlockers);
            pass_pair(&mut game);

            if let Action::AttackPlaneswalker {
                defender: walker, ..
            } = attack
            {
                assert_eq!(game.counter_count(walker.card, CounterKind::Loyalty), 2);
                assert!(game.state.stack.is_empty());
                assert!(game.state.ordering_triggers.is_empty());
                assert_eq!(game.state.players[player.index()].life, 20);
                continue;
            }

            let trigger = game
                .state
                .stack
                .iter()
                .chain(&game.state.ordering_triggers)
                .find(|item| item.source.is_some_and(|source| source.object == dealer))
                .expect("combat damage trigger");
            let receipt = trigger.creature_combat_event.as_ref().unwrap();
            assert_eq!((receipt.dealer, receipt.amount), (dealer, 3));
            assert_eq!(trigger.controller, player);
            assert_eq!(
                trigger
                    .attachment_trigger
                    .as_ref()
                    .map(|grant| (grant.grantor, grant.recipient)),
                grantor.map(|grantor| (grantor, dealer)),
            );
            if let Action::AttackBattle {
                defender: battle, ..
            } = attack
            {
                assert_eq!(trigger.event_object.as_ref().unwrap().object, battle);
                assert_eq!(game.counter_count(battle.card, CounterKind::Defense), 0);
                assert_eq!(game.object_ref(battle.card), battle);
                assert_eq!(game.object_view(battle.card).zone, Zone::Battlefield);
                let id = trigger.id;
                act(&mut game, Action::PutTrigger { id });
                let defeat = game.state.stack.last().unwrap();
                assert_eq!(defeat.kind, StackKind::SiegeDefeat);
                assert_eq!(defeat.controller, player);
                pass_pair(&mut game);
                assert_eq!(game.object_view(battle.card).zone, Zone::Exile);
                assert_eq!(game.actor(), Some(player));
                act(&mut game, Action::FinishResolutionCasts);
            } else {
                assert_eq!(trigger.damage_event.as_ref().unwrap().player, defender);
                assert_eq!(game.state.players[defender.index()].life, 17);
            }
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].life, 23);
        }
    }
}

const CREATURE_WAVE: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::SourceDealtDamageToOneOrMoreCreatures,
    &[Instruction::gain_life(1)],
);

#[test]
fn printed_and_granted_creature_hits_trigger_once_per_simultaneous_batch() {
    const TWO_WAVES: TriggeredAbility = TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[
            Instruction::DamageCreaturesBlockingSource(1),
            Instruction::DamageCreaturesBlockingSource(1),
        ],
    );
    const BODY: CardRules = CardRules {
        effect: Effect::Creature(2, 5),
        triggers: &[TWO_WAVES],
        ..CardRules::EMPTY
    };
    const PRINTED: CardRules = CardRules {
        triggers: &[TWO_WAVES, CREATURE_WAVE],
        ..BODY
    };
    const GRANT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
        ),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Granted(&CREATURE_WAVE.condition),
            ..CREATURE_WAVE
        }],
        ..CardRules::EMPTY
    };
    const EQUIPMENT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
        }],
        triggers: GRANT.triggers,
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PRINTED),
        (named("Bear Cub"), &BODY),
        (named("Opt"), &GRANT),
        (named("Swiftfoot Boots"), &EQUIPMENT),
    ]);
    for (player, name, provider) in [
        (Player::P0, "Grizzly Bears", None),
        (Player::P1, "Bear Cub", Some("Opt")),
        (Player::P1, "Bear Cub", Some("Swiftfoot Boots")),
    ] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, name, Zone::Battlefield);
        let dealer = game.object_ref(attacker);
        let grantor = provider.map(|card| {
            if card == "Swiftfoot Boots" {
                let gear = put(&mut game, player.other(), card, Zone::Battlefield);
                let reference = game.object_ref(gear);
                assert!(game.attach_equipment(reference, dealer));
                return reference;
            }
            let spell = put(&mut game, player.other(), card, Zone::Hand);
            act(&mut game, Action::Pass);
            cast(&mut game, spell, Some(Target::Card(attacker)));
            let grantor = game.object_ref(spell);
            settle(&mut game);
            grantor
        });
        let blockers =
            [(); 2].map(|_| put(&mut game, player.other(), "Hill Giant", Zone::Battlefield));
        start_attackers(&mut game);
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        for blocker in blockers {
            act(&mut game, Action::Block { attacker, blocker });
        }
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        assert_eq!(blockers.map(|id| game.object_view(id).damage), [2, 2]);
        assert_eq!(game.state.ordering_triggers.len(), 2, "{name} {provider:?}");
        for packet in &game.state.ordering_triggers {
            assert_eq!(packet.controller, player);
            assert_eq!(packet.source.unwrap().object, dealer);
            assert_eq!(
                packet
                    .attachment_trigger
                    .as_ref()
                    .map(|grant| (grant.grantor, grant.recipient)),
                grantor.map(|grantor| (grantor, dealer))
            );
            let event = packet.event_object.as_ref().unwrap();
            assert_eq!(event.object, game.object_ref(blockers[0]));
            assert_eq!(
                event.semantic_objects.as_deref().map(Vec::as_slice),
                Some(&[DamageSourceRef::Object(game.object_ref(blockers[1]))][..])
            );
        }
        let action = Action::PutTrigger {
            id: game.state.ordering_triggers[0].id,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let saved = game.snapshot();
        let mut indexed = game.clone();
        act(&mut game, action.clone());
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        game.move_object(attacker, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 22);
        assert_eq!(game.state.players[player.other().index()].life, 20);
    }
}

#[test]
fn creature_damage_batches_require_actual_hits_and_preserve_per_recipient_triggers() {
    const BOTH: CardRules = CardRules {
        effect: Effect::Creature(2, 5),
        triggers: &[
            CREATURE_WAVE,
            TriggeredAbility::untargeted(
                TriggerCondition::SourceDealtDamageToCreature { any_subtype: &[] },
                &[Instruction::gain_life(3)],
            ),
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BOTH)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    game.add_counter(battle, CounterKind::Defense, 4);
    game.set_battle_protector(game.object_ref(battle), opponent);
    game.state.objects[first as usize].gained_keywords = Keywords::PREVENT_COMBAT_TO;
    let event = |game: &Game, dealer, target, amount| DamageEvent {
        source: game.damage_source(dealer),
        target,
        amount,
        preventable: true,
        combat: true,
    };
    let prevented = event(&game, source, Target::Card(first), 1);
    game.apply_damage_batch(&[
        prevented,
        event(&game, source, Target::Card(second), 0),
        event(&game, source, Target::Player(opponent), 1),
        event(&game, source, Target::Card(walker), 1),
        event(&game, source, Target::Card(battle), 1),
    ]);
    assert!(!game.advance_replacements(false));
    assert!(game.state.pending_triggers.is_empty());
    assert_eq!(game.object_view(first).damage, 0);
    assert_eq!(game.state.players[opponent.index()].life, 19);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 3);
    let stale = event(&game, source, Target::Card(second), 1);
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    game.apply_damage_batch(&[stale]);
    assert!(!game.advance_replacements(false));
    assert!(game.state.pending_triggers.is_empty());

    let hit = event(&game, source, Target::Card(first), 1);
    game.apply_damage_batch(&[
        DamageEvent {
            preventable: false,
            ..hit
        },
        DamageEvent {
            preventable: false,
            ..hit
        },
        event(&game, source, Target::Card(second), 1),
        event(&game, other, Target::Card(second), 1),
    ]);
    assert!(!game.advance_replacements(false));
    for (dealer, expected) in [(source, [1, 2]), (other, [1, 1])] {
        let mut counts = [0; 2];
        for packet in &game.state.pending_triggers {
            if packet.source.unwrap().object == game.object_ref(dealer) {
                let StackKind::TriggeredAbility { ability } = packet.kind else {
                    panic!("damage trigger");
                };
                counts[usize::from(ability)] += 1;
            }
        }
        assert_eq!(counts, expected);
    }
}

#[test]
fn attached_combat_damage_filters_recipients_and_retains_the_exact_bearer() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AttachedDealtCombatDamageToPlayerOrBattle,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::DamageEventAmount,
            )],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Swiftfoot Boots"), &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let equipment = put(&mut game, opponent, "Swiftfoot Boots", Zone::Battlefield);
    let (bearer, other, equipment) = (
        game.object_ref(bearer),
        game.object_ref(other),
        game.object_ref(equipment),
    );
    assert!(game.attach_equipment(equipment, bearer));
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 4);
    let battle = game.object_ref(battle);
    game.set_battle_protector(battle, opponent);
    let walker = put(
        &mut game,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let damage = [
        (bearer, Target::Player(opponent), 1, true),
        (bearer, Target::Player(opponent), 2, true),
        (bearer, Target::Card(battle.card), 2, true),
        (bearer, Target::Card(walker), 3, true),
        (bearer, Target::Player(opponent), 1, false),
        (other, Target::Player(opponent), 1, true),
    ]
    .map(|(dealer, target, amount, combat)| DamageEvent {
        source: game.damage_source(dealer.card),
        target,
        amount,
        preventable: true,
        combat,
    });
    game.apply_damage_batch(&damage);
    game.state_based_actions();
    game.prepare_triggers();
    assert_eq!(game.state.ordering_triggers.len(), 2);
    for trigger in &game.state.ordering_triggers {
        assert_eq!(trigger.source.unwrap().object, equipment);
        assert_eq!(trigger.controller, opponent);
        let receipt = trigger.creature_combat_event.as_deref().unwrap();
        assert_eq!(receipt.dealer, bearer);
        if let Some(event) = trigger.damage_event {
            assert_eq!(
                (event.player, event.amount, receipt.amount),
                (opponent, 3, 3)
            );
        } else {
            assert_eq!(trigger.event_object.as_ref().unwrap().object, battle);
            assert_eq!(receipt.amount, 2);
        }
    }
    assert_eq!(game.counter_count(battle.card, CounterKind::Defense), 2);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    let id = game.state.ordering_triggers[0].id;
    act(&mut game, Action::PutTrigger { id });
    assert!(game.attach_equipment(equipment, other));
    assert_eq!(game.state.players[opponent.index()].life, 15);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

#[test]
fn attached_player_combat_damage_observes_only_players_and_the_exact_bearer() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::AttachedDealtCombatDamageToPlayer,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::DamageEventAmount,
            )],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Swiftfoot Boots"), &OBSERVER)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let equipment = put(&mut game, opponent, "Swiftfoot Boots", Zone::Battlefield);
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    let equipment = game.object_ref(equipment);
    assert!(game.attach_equipment(equipment, game.object_ref(bearer)));
    game.add_counter(battle, CounterKind::Defense, 4);
    game.set_battle_protector(game.object_ref(battle), opponent);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let damage = [
        (bearer, Target::Card(battle), 1, true),
        (bearer, Target::Card(walker), 1, true),
        (bearer, Target::Card(creature), 1, true),
        (bearer, Target::Player(opponent), 1, false),
        (other, Target::Player(opponent), 1, true),
        (bearer, Target::Player(opponent), 0, true),
    ]
    .map(|(dealer, target, amount, combat)| DamageEvent {
        source: game.damage_source(dealer),
        target,
        amount,
        preventable: true,
        combat,
    });
    game.apply_damage_batch(&damage);
    assert!(
        game.state.pending_triggers.is_empty(),
        "no player combat damage from the bearer"
    );

    let event = DamageEvent {
        source: game.damage_source(bearer),
        target: Target::Player(opponent),
        amount: 1,
        preventable: true,
        combat: true,
    };
    game.apply_damage_batch(&[event, DamageEvent { amount: 2, ..event }]);
    let [trigger] = game.state.pending_triggers.as_slice() else {
        panic!("one event per damaged player");
    };
    assert_eq!(trigger.source.unwrap().object, equipment);
    assert_eq!(trigger.damage_event.as_ref().unwrap().player, opponent);
    assert_eq!(trigger.damage_event.as_ref().unwrap().amount, 3);
    assert_eq!(
        trigger.creature_combat_event.as_ref().unwrap().dealer,
        game.object_ref(bearer)
    );
    assert!(game.attach_equipment(equipment, game.object_ref(other)));
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);
}

#[test]
fn actual_damaged_player_binds_planeswalker_controller_or_battle_protector() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 5),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: true,
                one_or_more: false,
            },
            targets: TargetPlan::Single(TargetSpec::one(
                TargetRule::DamagedPlayerPlaneswalkerOrProtectedBattle,
            )),
            program: &[Instruction::Damage {
                amount: AmountValue::DamageEventAmount,
                mode: DamageMode::Normal,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let [walker, wrong_walker] = [
        (opponent, "Ajani, Caller of the Pride"),
        (player, "Chandra, Flameshaper"),
    ]
    .map(|(controller, name)| {
        let id = put(&mut game, controller, name, Zone::Battlefield);
        game.add_counter(id, CounterKind::Loyalty, 5);
        id
    });
    let [battle, wrong_battle] = [player, opponent].map(|controller| {
        let id = put(
            &mut game,
            controller,
            "@fixture/siege-front",
            Zone::Battlefield,
        );
        game.add_counter(id, CounterKind::Defense, 5);
        game.set_battle_protector(game.object_ref(id), controller.other());
        id
    });
    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    let choose = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    let options = game.legal_actions();
    assert_eq!(
        options
            .iter()
            .filter(|action| **action != Action::Concede)
            .cloned()
            .collect::<Vec<_>>(),
        [choose(walker), choose(battle)],
    );
    let battle_action = options
        .iter()
        .position(|action| *action == choose(battle))
        .unwrap();

    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, game.revision(), battle_action)
        .unwrap();
    act(&mut game, choose(battle));
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 3);
    assert_eq!(game.counter_count(wrong_battle, CounterKind::Defense), 5);

    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, choose(walker));
    indexed.change_controller(indexed.object_ref(walker), player);
    settle(&mut indexed);
    for id in [walker, wrong_walker] {
        assert_eq!(indexed.counter_count(id, CounterKind::Loyalty), 5);
    }
}

const COHORT_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCombatDamageCohort("Dragon"),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GainLife(PlayerSet::Controller, AmountValue::DamageEventAmount),
            Instruction::MayReturnCombatDamageContributor,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn combat_damage_cohorts_group_each_recipient_and_keep_exact_return_options() {
    let _rules = fixture_rules::activate(&[(named("Impact Tremors"), &COHORT_OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.state.players[opponent.index()].life = 80;
    put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let first = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
    let leaves = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
    let borrowed = put(&mut game, opponent, "Shivan Dragon", Zone::Battlefield);
    game.state.objects[borrowed as usize].controller = player;
    let battle_dragon = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let siege = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(siege, CounterKind::Defense, 8);
    let battle = game.object_ref(siege);
    game.set_battle_protector(battle, opponent);
    let [first, leaves, borrowed, battle_dragon, bear] =
        [first, leaves, borrowed, battle_dragon, bear].map(|id| game.object_ref(id));
    game.state.objects[first.card as usize].gained_keywords = Keywords::DOUBLE_STRIKE;
    game.state.objects[borrowed.card as usize].gained_keywords = Keywords::HEXPROOF;
    let contributors = |packet: &SpellView| {
        let event = packet.event_object.as_ref().unwrap();
        let mut objects: Vec<_> = std::iter::once(DamageSourceRef::Object(event.object))
            .chain(
                event
                    .semantic_objects
                    .iter()
                    .flat_map(|rows| rows.iter())
                    .copied(),
            )
            .collect();
        objects.sort_unstable();
        objects
    };

    start_attackers(&mut game);
    for object in [first, leaves, borrowed, bear] {
        act(&mut game, Action::Attack { card: object.card });
    }
    act(
        &mut game,
        Action::AttackBattle {
            card: battle_dragon.card,
            defender: battle,
        },
    );
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);

    assert_eq!(game.state.step, Step::FirstStrikeDamage);
    assert_eq!(game.state.stack.len(), 1);
    let first_strike = game.state.stack.last().unwrap();
    assert_eq!(first_strike.damage_event.unwrap().player, opponent);
    assert_eq!(contributors(first_strike), [DamageSourceRef::Object(first)]);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.state.players[player.index()].life, 25);
    pass_pair(&mut game);

    assert_eq!(game.state.step, Step::CombatDamage);
    let grouped = &game.state.ordering_triggers;
    assert_eq!(grouped.len(), 2);
    let player_packet = grouped
        .iter()
        .find(|packet| packet.event_player == Some(opponent))
        .unwrap();
    assert_eq!(player_packet.damage_event.unwrap().amount, 15);
    assert_eq!(
        contributors(player_packet),
        [first, leaves, borrowed].map(DamageSourceRef::Object)
    );
    let battle_packet = grouped
        .iter()
        .find(|packet| packet.event_player.is_none())
        .unwrap();
    assert_eq!(
        battle_packet.event_object.as_ref().unwrap().facts,
        EventObjectFacts::CombatDamageCohort {
            battle: Some(battle),
            amount: 5
        }
    );
    assert_eq!(
        contributors(battle_packet),
        [DamageSourceRef::Object(battle_dragon)]
    );
    let battle_trigger = battle_packet.id;
    act(&mut game, Action::PutTrigger { id: battle_trigger });

    // The exact incarnation may still be returned after control changes.
    // A contributor that left and reentered is a new permanent.
    game.change_controller(borrowed, opponent);
    game.move_object(leaves.card, Zone::Hand);
    game.move_object(leaves.card, Zone::Battlefield);
    let returned = game.object_ref(leaves.card);
    assert_ne!(returned, leaves);
    pass_pair(&mut game);
    let choices: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseEffectObject { object } => Some(object),
            _ => None,
        })
        .collect();
    assert_eq!(choices, [first, borrowed]);
    let action = Action::ChooseEffectObject { object: borrowed };
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let revision = game.revision();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    act(&mut game, action.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(borrowed.card).zone, Zone::Hand);
    assert_eq!(game.hand_count(opponent), 1);
    assert_eq!(game.state.players[player.index()].life, 40);

    pass_pair(&mut game);
    assert!(game.legal_actions().contains(&Action::ChooseEffectObject {
        object: battle_dragon
    }));
    assert!(
        !game
            .legal_actions()
            .contains(&Action::ChooseEffectObject { object: first })
    );
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.state.players[player.index()].life, 45);
    assert_eq!(game.counter_count(siege, CounterKind::Defense), 3);
}

#[test]
fn combat_damage_cohorts_keep_a_dead_contributor_and_combine_its_damage() {
    let _rules = fixture_rules::activate(&[(named("Impact Tremors"), &COHORT_OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let dying = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
    let survivor = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Shivan Dragon", Zone::Battlefield);
    let dead_source = game.object_ref(dying);
    let survivor = game.object_ref(survivor);
    let damage = [
        (dying, Target::Player(opponent), 1),
        (dying, Target::Player(opponent), 2),
        (survivor.card, Target::Player(opponent), 3),
        (blocker, Target::Card(dying), 5),
    ]
    .map(|(dealer, target, amount)| DamageEvent {
        source: game.damage_source(dealer),
        target,
        amount,
        preventable: true,
        combat: true,
    });
    game.apply_damage_batch(&damage);
    game.state_based_actions();
    game.prepare_triggers();
    assert_eq!(game.object_view(dying).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.damage_event.unwrap().amount, 6);
    let event = trigger.event_object.as_ref().unwrap();
    assert_eq!(event.object, dead_source);
    assert_eq!(
        event.semantic_objects.as_deref().map(Vec::as_slice),
        Some(&[DamageSourceRef::Object(survivor)][..])
    );
    pass_pair(&mut game);
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseEffectObject { object: survivor })
    );
    assert!(!game.legal_actions().contains(&Action::ChooseEffectObject {
        object: dead_source
    }));
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.state.players[player.index()].life, 26);
}

#[test]
fn an_exact_source_must_be_blocked_and_two_blockers_trigger_it_once() {
    let _rules = fixture_rules::activate(&[(named("Hill Giant"), &BLOCKED_OBSERVER)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let reserve = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let first = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
    game.state.objects[reserve as usize].tapped = true;
    choose(&mut game, |action| {
        matches!(action,
            Action::Activate { card, ability: 0, .. }
            | Action::AnnounceActivate { card, ability: 0, .. } if *card == source)
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.block_requirement_weight(source), 1);

    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(&mut game, Action::FinishBlockers);
    for blocker in [first, second] {
        act(
            &mut game,
            Action::Block {
                blocker,
                attacker: source,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    let exact = game.object_ref(source);
    assert_eq!(
        game.state.stack[0].event_object.as_ref().unwrap().object,
        exact
    );
    settle(&mut game);
    assert!(!game.object_view(source).tapped);
    assert!(!game.object_view(reserve).tapped);
    assert_eq!(
        game.state.combat_rules.as_ref().unwrap().after_combat[0].remaining,
        1
    );

    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    assert_ne!(game.object_ref(source), exact);
    assert_eq!(game.block_requirement_weight(source), 0);
}

#[test]
fn becomes_blocked_by_creature_dispatches_to_each_exact_blocker() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 4),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlockedByCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Entering, -2, 1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let returned = game.object_ref(second);
    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    for blocker in [first, second] {
        act(&mut game, Action::Block { blocker, attacker });
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.ordering_triggers.len(), 2);
    assert!(
        game.state.ordering_triggers.iter().all(|trigger| {
            trigger.source.unwrap().id == attacker && trigger.targets.is_empty()
        })
    );
    let first_trigger = game.state.ordering_triggers[0].id;
    act(&mut game, Action::PutTrigger { id: first_trigger });
    assert!(
        game.state
            .stack
            .iter()
            .any(|trigger| trigger.entering_object == Some(returned))
    );
    game.move_object(second, Zone::Exile);
    game.move_object(second, Zone::Battlefield);
    assert_ne!(game.object_ref(second), returned);
    settle(&mut game);
    assert_eq!(
        game.stats(first),
        Stats {
            power: 1,
            toughness: 5
        }
    );
    assert_eq!(
        game.stats(second),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        game.stats(attacker),
        Stats {
            power: 3,
            toughness: 4
        }
    );
}

#[test]
fn blocker_controller_is_current_or_last_known_for_each_exact_blocker() {
    const DRAIN: CardRules = CardRules {
        effect: Effect::Creature(8, 6),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlockedByCreature,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::EventObjectController, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRAIN)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    for blocker in [first, second] {
        act(&mut game, Action::Block { blocker, attacker });
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.ordering_triggers.len(), 2);
    let stolen = game.object_ref(second);
    game.change_controller(stolen, player);
    for blink in [false, true] {
        let mut branch = game.clone();
        if blink {
            branch.move_object(second, Zone::Exile);
            branch.move_object(second, Zone::Battlefield);
            assert_ne!(branch.object_ref(second), stolen);
            assert_eq!(branch.object_view(second).controller, defender);
        }
        while matches!(branch.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut branch, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut branch);
        assert_eq!(branch.state.players[player.index()].life, 22);
        assert_eq!(branch.state.players[defender.index()].life, 18);
    }
}

#[test]
fn a_defender_trigger_rechecks_only_the_original_attack_declaration() {
    let _rules = fixture_rules::activate(&[
        (named("Hill Giant"), &DEFENDER_OBSERVER),
        (named("Opt"), &REPLACE_ATTACKER),
    ]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        defender,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let siege = spawn(
        &mut game,
        attacker,
        named("@fixture/siege-front"),
        Zone::Battlefield,
    );
    game.add_counter(siege, CounterKind::Defense, 8);
    game.set_battle_protector(game.object_ref(siege), defender);
    let battle = game.object_ref(siege);
    let walker = game.object_ref(walker);
    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: first });
    let mut battle_route = game.clone();
    act(
        &mut battle_route,
        Action::AttackBattle {
            card: second,
            defender: battle,
        },
    );
    act(&mut battle_route, Action::FinishAttackers);
    assert!(battle_route.state.stack.is_empty());

    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: second,
            defender: walker,
        },
    );
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].event_player, Some(attacker));

    let first_ref = game.object_ref(first);
    for phase in [false, true] {
        let mut removed = game.clone();
        if phase {
            removed.phase_out_batch(&[first]);
        } else {
            removed.remove_from_combat(first, first_ref);
            // This later departure does not restore the removed combat membership.
            removed.move_object(first, Zone::Exile);
        }
        assert_eq!(removed.state.attackers.len(), 1);
        settle(&mut removed);
        assert_eq!(removed.state.players[attacker.index()].life, 20);
        assert_eq!(
            removed.state.players[defender.index()].cards_drawn_this_turn,
            0
        );
    }

    let mut replaced = game.clone();
    let answer = put(&mut replaced, attacker, "Opt", Zone::Hand);
    cast(&mut replaced, answer, Some(Target::Card(first)));
    pass_pair(&mut replaced);
    if matches!(replaced.state.pending, Pending::Mobilize { .. }) {
        act(
            &mut replaced,
            Action::ChooseMobilizeDefender {
                defender: CombatDefender::Player(defender),
            },
        );
    }
    assert_eq!(replaced.object_view(first).zone, Zone::Graveyard);
    assert_eq!(replaced.state.attackers.len(), 2);
    assert!(
        replaced
            .state
            .attackers
            .iter()
            .any(|row| replaced.object_view(row.card).is_token())
    );
    settle(&mut replaced);
    assert_eq!(replaced.state.players[attacker.index()].life, 17);
    assert_eq!(
        replaced.state.players[defender.index()].cards_drawn_this_turn,
        1
    );

    let mut blinked = game.clone();
    blinked.move_object(first, Zone::Exile);
    blinked.move_object(first, Zone::Battlefield);
    assert_ne!(blinked.object_ref(first), first_ref);
    settle(&mut blinked);
    assert_eq!(blinked.state.players[attacker.index()].life, 17);

    settle(&mut game);
    assert_eq!(game.state.players[attacker.index()].life, 17);
    assert_eq!(
        game.state.players[defender.index()].cards_drawn_this_turn,
        1
    );
}

const BACKUP_DONOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Backup,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantBackupAbilities(BackupGrants {
                    keywords: Keywords::FLYING,
                    triggers: &[1],
                    activations: &[0],
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesTapped,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
    ],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Tap(Subject::Source), Instruction::gain_life(2)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn backup_places_counters_on_self_and_grants_other_creatures_only_the_listed_slots() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BACKUP_DONOR)]);
    let player = Player::P0;
    for target_self in [false, true] {
        let mut game = scenario(player);
        let other = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let donor = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, donor, None);
        pass_pair(&mut game);
        let recipient = if target_self { donor } else { other };
        let reference = game.object_ref(recipient);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(recipient),
            },
        );
        settle(&mut game);

        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
        assert!(
            game.keywords(donor)
                .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
        );
        let activation = if target_self {
            assert!(game.observe(player).temporary_abilities.is_empty());
            assert!(game.observe(player).self_granted_abilities.is_none());
            Action::AnnounceActivate {
                card: donor,
                ability: 0,
                counter_payment: Counters::default(),
            }
        } else {
            assert!(game.keywords(other).contains(Keywords::FLYING));
            assert!(!game.keywords(other).contains(Keywords::VIGILANCE));
            let view = game.observe(player);
            let trigger = view.temporary_abilities[0];
            let activation = view.self_granted_abilities.as_ref().unwrap()[0];
            assert_eq!(trigger.recipient, reference);
            assert_eq!(trigger.ability, 1);
            assert_eq!(activation.timestamp, trigger.timestamp);
            let action = Action::AnnounceSelfGrantedAbility {
                source: reference,
                grant_timestamp: activation.timestamp,
                counter_payment: Counters::default(),
            };
            reject(&mut game, action.clone());
            act(&mut game, Action::Pass);
            action
        };
        let controller = game.actor().unwrap();
        act(&mut game, activation);
        pay(&mut game);
        settle(&mut game);
        assert!(game.object_view(recipient).tapped);
        assert_eq!(game.state.players[controller.index()].life, 23);
        assert_eq!(game.state.players[controller.other().index()].life, 20);
    }
}

const BACKUP_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(
            &TriggerCondition::ControlledCreatureTargetedByBackup,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyRelatedTriggeredAbility],
    }],
    ..CardRules::EMPTY
};

#[test]
fn backup_copy_preserves_source_and_frozen_grants_when_retargeted() {
    const COUNTER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
            &[Instruction::Counter],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BACKUP_DONOR),
        (Card::HillGiant, &BACKUP_OBSERVER),
        (named("Opt"), &COUNTER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let donor = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, donor, None);
    pass_pair(&mut game);
    let source = game.object_ref(donor);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    assert_eq!(game.state.stack.len(), 2);
    let mut countered = game.clone();
    let original = countered.state.stack[0].id;
    let counter = put(&mut countered, player, "Opt", Zone::Hand);
    cast(&mut countered, counter, Some(Target::Stack(original)));
    pass_pair(&mut countered);
    assert_eq!(countered.state.stack.len(), 1);
    pass_pair(&mut countered);
    act(&mut countered, Action::FinishStackTargets);
    settle(&mut countered);
    assert_eq!(countered.counter_count(recipient, CounterKind::PlusOne), 1);
    assert_eq!(
        countered.observe(player).temporary_abilities[0].grantor,
        source,
    );

    pass_pair(&mut game);
    let retarget = Action::SetStackTarget {
        index: 0,
        target: Target::Card(donor),
    };
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == retarget)
        .unwrap();
    let saved = game.snapshot();

    let mut raw = game.clone();
    let mut indexed = game.clone();
    act(&mut raw, retarget);
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    for branch in [&mut raw, &mut indexed] {
        act(branch, Action::FinishStackTargets);
        settle(branch);
        assert_eq!(branch.counter_count(donor, CounterKind::PlusOne), 1);
        assert_eq!(branch.counter_count(recipient, CounterKind::PlusOne), 1);
        assert_eq!(branch.observe(player).temporary_abilities.len(), 1);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );

    // The unretargeted copy and the original lend distinct triggered abilities
    // even after their common donor has left the battlefield.
    act(&mut game, Action::FinishStackTargets);
    let removal = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(donor)));
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 2);
    let grants = game.observe(player).temporary_abilities;
    assert_eq!(grants.len(), 2);
    assert!(
        grants
            .iter()
            .all(|grant| grant.grantor == source && grant.ability == 1)
    );
    assert_ne!(grants[0].timestamp, grants[1].timestamp);
}

const ATTACK_HISTORY_REWARD: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersOnCreaturesThatAttackedThisTurn {
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attack_history_counters_use_live_declarations_across_controllers() {
    let _rules = fixture_rules::activate(&[
        (named("Impact Tremors"), &ATTACK_HISTORY_REWARD),
        (named("Opt"), &REPLACE_ATTACKER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let repeated = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let borrowed = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blinked = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let replacement = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let idle = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);

    start_attackers(&mut game);
    for card in [repeated, borrowed, blinked, replacement] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    game.state.objects[repeated as usize].tapped = false;
    game.state.attackers.clear();
    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: repeated });
    act(&mut game, Action::FinishAttackers);

    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(replacement)));
    pass_pair(&mut game);
    if let Some(choice) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseEntryAttackingDefender { .. }))
    {
        act(&mut game, choice);
    }
    settle(&mut game);
    let entering = game
        .observe(player)
        .objects
        .iter()
        .find(|object| {
            object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(5329)
        })
        .unwrap()
        .reference;
    assert!(game.state.attackers.iter().any(|a| a.card == entering.card));
    assert!(!game.state.attacked_this_turn.contains(&entering));

    let stale = game.object_ref(blinked);
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(blinked, Zone::Exile);
    game.move_object(blinked, Zone::Battlefield);
    assert_ne!(game.object_ref(blinked), stale);
    game.change_controller(game.object_ref(borrowed), opponent);
    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let revision = game.revision();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for id in [repeated, borrowed] {
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 1);
    }
    for id in [blinked, replacement, idle, entering.card] {
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 0);
    }
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(actor, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn attack_trigger_damages_only_the_current_or_last_player_or_planeswalker_defender() {
    const ATTACKER: CardRules = CardRules {
        effect: Effect::Creature(1, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageAttackedPlayerOrPlaneswalker(1)],
        }],
        ..CardRules::EMPTY
    };
    let card = named("Goblin Piker");
    let _rules = fixture_rules::activate(&[(card, &ATTACKER)]);
    let player = Player::P0;
    let defender = player.other();
    let mut root = scenario(player);
    let attacker = spawn(&mut root, player, card, Zone::Battlefield);
    let source = root.object_ref(attacker);
    let walker = put(
        &mut root,
        defender,
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    let alternate = put(
        &mut root,
        defender,
        "Sorin the Mirthless",
        Zone::Battlefield,
    );
    let battle = put(&mut root, player, "@fixture/siege-front", Zone::Battlefield);
    for id in [walker, alternate] {
        root.add_counter(id, CounterKind::Loyalty, 4);
    }
    root.add_counter(battle, CounterKind::Defense, 6);
    let first = root.object_ref(walker);
    let second = root.object_ref(alternate);
    let siege = root.object_ref(battle);
    root.set_battle_protector(siege, defender);
    start_attackers(&mut root);

    let declare = |game: &mut Game, action| {
        act(game, action);
        act(game, Action::FinishAttackers);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.source.unwrap().object, source);
        assert!(trigger.targets.is_empty());
    };
    let mut attacking_walker = root.clone();
    declare(
        &mut attacking_walker,
        Action::AttackPlaneswalker {
            card: attacker,
            defender: first,
        },
    );
    let mut direct = attacking_walker.clone();
    settle(&mut direct);
    assert_eq!(direct.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(direct.state.players[defender.index()].life, 20);

    let mut reassigned = attacking_walker.clone();
    reassigned.state.attackers[0].defender = Some(CombatDefender::Planeswalker(second));
    let mut departed = reassigned.clone();
    departed.move_object(attacker, Zone::Exile);
    departed.move_object(attacker, Zone::Battlefield);
    assert_ne!(departed.object_ref(attacker), source);
    for mut branch in [reassigned, departed] {
        settle(&mut branch);
        assert_eq!(branch.counter_count(walker, CounterKind::Loyalty), 4);
        assert_eq!(branch.counter_count(alternate, CounterKind::Loyalty), 3);
        assert_eq!(branch.state.players[defender.index()].life, 20);
    }

    let mut left_combat = attacking_walker.clone();
    left_combat.remove_from_combat(attacker, source);
    let mut protected = attacking_walker.clone();
    protected.state.objects[walker as usize].gained_keywords = Keywords::PROTECTION_RED;
    let mut blinked_walker = attacking_walker;
    blinked_walker.move_object(attacker, Zone::Exile);
    blinked_walker.move_object(walker, Zone::Exile);
    blinked_walker.move_object(walker, Zone::Battlefield);
    blinked_walker.add_counter(walker, CounterKind::Loyalty, 4);
    assert_ne!(blinked_walker.object_ref(walker), first);
    for mut branch in [left_combat, protected, blinked_walker] {
        let loyalty = branch.counter_count(walker, CounterKind::Loyalty);
        settle(&mut branch);
        assert_eq!(branch.counter_count(walker, CounterKind::Loyalty), loyalty);
        assert_eq!(branch.counter_count(alternate, CounterKind::Loyalty), 4);
        assert_eq!(branch.state.players[defender.index()].life, 20);
    }

    let mut attacking_battle = root.clone();
    declare(
        &mut attacking_battle,
        Action::AttackBattle {
            card: attacker,
            defender: siege,
        },
    );
    settle(&mut attacking_battle);
    assert_eq!(
        attacking_battle.counter_count(battle, CounterKind::Defense),
        6
    );
    assert_eq!(attacking_battle.state.players[defender.index()].life, 20);

    declare(&mut root, Action::Attack { card: attacker });
    settle(&mut root);
    assert_eq!(root.state.players[defender.index()].life, 19);
}

fn declare_pair(game: &mut Game, attacker: CardId, blocker: CardId) {
    start_attackers(game);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    pass_pair(game);
    act(game, Action::Block { attacker, blocker });
    act(game, Action::FinishBlockers);
}

#[test]
fn merely_becoming_blocked_uses_one_damage_batch_and_the_defenders_private_hand() {
    const BLOCKED: CardRules = CardRules {
        effect: Effect::Creature(2, 5),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DamageCreaturesBlockingSource(1),
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::CREATURES,
                    predicates: &[TargetPredicate::AttackingOrBlocking],
                    effect: BattlefieldGroupEffect::Damage {
                        amount: AmountValue::Fixed(1),
                        players: GroupDamagePlayers::None,
                        target_amount: 0,
                        exile_if_dies: None,
                    },
                },
                Instruction::LookEventPlayerHand,
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCKED)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let attacker = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let reserve = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let secret = put(&mut game, p.other(), "Forest", Zone::Hand);
    start_attackers(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    for blocker in [first, second] {
        act(&mut game, Action::Block { attacker, blocker });
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    for leave in [false, true] {
        let mut branch = game.clone();
        if leave {
            branch.move_object(attacker, Zone::Hand);
        }
        pass_pair(&mut branch);
        assert_eq!(branch.object_view(first).damage, 2);
        assert_eq!(branch.object_view(second).damage, 2);
        assert_eq!(branch.object_view(reserve).damage, 0);
        if !leave {
            assert_eq!(branch.object_view(attacker).damage, 1);
        }
        assert!(branch.observe(p.other()).hand_choice.is_none());
        let view = branch.observe(p).hand_choice.unwrap();
        assert_eq!(view.victim, Some(p.other()));
        assert_eq!(view.inspected_cards.unwrap()[0].id, secret);
        act(&mut branch, Action::ChooseHandCard { object: None });
        assert_eq!(branch.object_view(secret).zone, Zone::Hand);
    }
}

#[test]
fn block_pair_schedules_only_the_nonblack_counterpart_and_preserves_its_incarnation() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreatureWithoutColor(
                    ChoiceColor::Black,
                ),
                targets: TargetPlan::NONE,
                program: &[Instruction::ScheduleStepWithEventObject {
                    step: TriggerStep::EndCombat,
                    ability: 1,
                }],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::NONE,
                program: &[Instruction::destroy_permanent(Subject::Event)],
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let mut negative = game.clone();
    let black = put(
        &mut negative,
        p.other(),
        "Walking Corpse",
        Zone::Battlefield,
    );
    declare_pair(&mut negative, source, black);
    assert!(negative.state.stack.is_empty());
    declare_pair(&mut game, source, other);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    game.move_object(source, Zone::Graveyard);
    for blink in [false, true] {
        let mut branch = game.clone();
        if blink {
            branch.move_object(other, Zone::Exile);
            branch.move_object(other, Zone::Battlefield);
        }
        branch.begin_step(Step::EndCombat);
        branch.give_priority();
        branch.prepare_triggers();
        assert_eq!(branch.state.stack.len(), 1);
        settle(&mut branch);
        assert_eq!(branch.on_battlefield(other), blink);
    }
}

#[test]
fn artifact_and_color_blocker_filters_are_separate_and_only_regeneration_is_bypassed() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(1, 4),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfBecomesBlockedByArtifactCreature,
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(1)],
            },
            TriggeredAbility {
                condition: TriggerCondition::SelfBecomesBlockedByCreatureWithColor(
                    ChoiceColor::Green,
                ),
                targets: TargetPlan::NONE,
                program: &[Instruction::DestroyPermanent {
                    subject: Subject::Event,
                    regenerate: false,
                }],
            },
        ],
        ..CardRules::EMPTY
    };
    const REGEN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::Regenerate(Subject::Targets)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER), (named("Opt"), &REGEN)]);
    let p = Player::P0;
    for (name, life, survives) in [
        ("Bear Cub", 20, false),
        ("Ornithopter", 21, true),
        ("Walking Corpse", 20, true),
    ] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut game, p.other(), name, Zone::Battlefield);
        let spell = put(&mut game, p, "Opt", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(blocker)));
        settle(&mut game);
        assert_eq!(game.observe(p).regeneration_shields.len(), 1);
        declare_pair(&mut game, source, blocker);
        if !survives {
            let mut branch = game.clone();
            branch.add_counter(blocker, CounterKind::Shield, 1);
            settle(&mut branch);
            assert!(branch.on_battlefield(blocker));
            assert_eq!(branch.counter_count(blocker, CounterKind::Shield), 0);
        }
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, life);
        assert_eq!(game.on_battlefield(blocker), survives);
    }
}

#[test]
fn event_aura_destruction_checks_the_exact_bearer_and_subtype_damage_uses_a_union() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(1, 5),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
                targets: TargetPlan::NONE,
                program: &[Instruction::DestroyAurasOnEventPermanent],
            },
            TriggeredAbility {
                condition: TriggerCondition::SourceDealtDamageToCreature {
                    any_subtype: &["Goblin", "Orc"],
                },
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(1)],
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let creature = put(&mut game, p.other(), "Masked Vandal", Zone::Battlefield);
    let aura = put(&mut game, p, "Knight's Pledge", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(
        game.state.objects[aura as usize].attached_to,
        Some(game.object_ref(creature))
    );
    declare_pair(&mut game, source, creature);
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
}

#[test]
fn regeneration_group_shields_other_current_creatures_once_and_ignores_hexproof() {
    const MAGIC: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[
                Instruction::Regenerate(Subject::Targets),
                Instruction::draw(1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                        INSTANT_KIND | SORCERY_KIND,
                    ))),
                    minimum: 2,
                    skip: 1,
                },
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::YourCreaturesExceptTargets,
                    predicates: &[],
                    effect: BattlefieldGroupEffect::Regenerate,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let spell = named("Opt");
    let _rules = fixture_rules::activate(&[(spell, &MAGIC)]);
    let caster = Player::P0;
    let opponent = caster.other();
    for (target_owner, mastery) in [(caster, true), (opponent, true), (caster, false)] {
        let mut game = scenario(caster);
        let primary = put(&mut game, target_owner, "Bear Cub", Zone::Battlefield);
        let another = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
        let foe = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let ref_another = game.object_ref(another);
        game.grant_keyword_effects(&[another], ref_another, Keywords::HEXPROOF);
        put(&mut game, caster, "Shock", Zone::Graveyard);
        if mastery {
            put(&mut game, caster, "Divination", Zone::Graveyard);
        }
        put(&mut game, caster, "Forest", Zone::Library);
        let spell = put(&mut game, caster, spell.name(), Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(primary)));
        settle(&mut game);
        assert_eq!(game.hand_count(caster), 1);
        let mut expected = vec![game.object_ref(primary)];
        if mastery {
            expected.push(ref_another);
        }
        let shields = game.observe(caster).regeneration_shields;
        assert_eq!(
            shields
                .iter()
                .map(|shield| shield.recipient)
                .collect::<Vec<_>>(),
            expected
        );
        let late = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
        let batch = [primary, another, foe, late].map(|id| game.object_ref(id));
        game.destroy_objects_outcome(batch);
        assert!(game.on_battlefield(primary) && game.object_view(primary).tapped);
        assert_eq!(game.on_battlefield(another), mastery);
        assert!(!game.on_battlefield(foe));
        assert!(!game.on_battlefield(late));
        assert!(game.observe(caster).regeneration_shields.is_empty());
    }
}
