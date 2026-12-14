//! Exact declaration cohorts and source-independent combat callbacks.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SOLDIER: Card = Card::test_index(5318);

const INSTALL: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    sorcery: false,
    once_per_turn: false,
    exhaust: false,
};

const fn delayed(program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program,
    }
}

const DECLARATION_CALLBACKS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::NontokenAttackDeclaration,
                ability: 0,
                once: false,
            }],
            ..INSTALL
        },
        ActivatedAbility {
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::AnyCreatureAttacks,
                ability: 1,
                once: false,
            }],
            ..INSTALL
        },
    ],
    triggers: &[
        delayed(&[Instruction::CreateTokensAttackingScaled {
            token: SOLDIER,
            amount: AmountValue::DeclaredAttackerCount,
        }]),
        delayed(&[Instruction::PutCounters {
            subject: Subject::Entering,
            kind: CounterKind::PlusOne,
            amount: 1,
        }]),
    ],
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, source: CardId, slot: u16) {
    choose(game, |action| {
        matches!(
            action,
            Action::Activate { card, ability, .. } | Action::AnnounceActivate { card, ability, .. }
                if *card == source && *ability == slot
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

fn start_declaration(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn packets(game: &Game) -> impl Iterator<Item = &SpellView> {
    game.state
        .stack
        .iter()
        .chain(&game.state.ordering_triggers)
        .chain(&game.state.pending_triggers)
}

fn finish_declaration_triggers(game: &mut Game, defender: Player) {
    for _ in 0..36 {
        if packets(game).next().is_none()
            && game.state.resolving.is_none()
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
                || *action
                    == Action::ChooseEntryAttackingDefender {
                        defender: CombatDefender::Player(defender),
                    }
        });
    }
    panic!("declaration-trigger resolution budget exhausted");
}

#[test]
fn declaration_callbacks_count_only_nontokens_and_keep_exact_counter_recipients() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &DECLARATION_CALLBACKS)]);
    for owner_is_active in [false, true] {
        let owner = Player::P0;
        let attacker = if owner_is_active {
            owner
        } else {
            owner.other()
        };
        let defender = attacker.other();
        let mut root = scenario(attacker);
        let source = spawn(&mut root, owner, definition, Zone::Battlefield);
        let first = put(&mut root, attacker, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut root, attacker, "Bear Cub", Zone::Battlefield);
        let token = spawn(&mut root, attacker, SOLDIER, Zone::Battlefield);
        if !owner_is_active {
            act(&mut root, Action::Pass);
        }
        activate(&mut root, source, 0);
        if !owner_is_active {
            act(&mut root, Action::Pass);
        }
        activate(&mut root, source, 1);
        root.move_object(source, Zone::Graveyard);
        start_declaration(&mut root);

        let mut token_only = root.clone();
        act(&mut token_only, Action::Attack { card: token });
        act(&mut token_only, Action::FinishAttackers);
        assert_eq!(packets(&token_only).count(), 1);
        finish_declaration_triggers(&mut token_only, defender);
        assert_eq!(token_only.counter_count(token, CounterKind::PlusOne), 1);

        for card in [first, second, token] {
            act(&mut root, Action::Attack { card });
        }
        let saved = root.snapshot();
        let action_index = root
            .legal_actions()
            .iter()
            .position(|action| *action == Action::FinishAttackers)
            .unwrap();
        let mut indexed = root.clone();
        indexed
            .apply_index(attacker, root.revision(), action_index)
            .unwrap();
        act(&mut root, Action::FinishAttackers);
        assert_eq!(indexed.snapshot(), root.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);
        assert_eq!(packets(&root).count(), 4);
        let exact = root.object_ref(first);
        root.move_object(first, Zone::Exile);
        root.move_object(first, Zone::Battlefield);
        assert_ne!(root.object_ref(first), exact);
        let original_objects = root.state.objects.len();
        finish_declaration_triggers(&mut root, defender);
        assert_eq!(root.counter_count(first, CounterKind::PlusOne), 0);
        assert_eq!(root.counter_count(second, CounterKind::PlusOne), 1);
        assert_eq!(root.counter_count(token, CounterKind::PlusOne), 1);
        assert_eq!(root.state.objects.len(), original_objects + 2);
        for raw in original_objects..root.state.objects.len() {
            let soldier = root.object_view(raw as CardId);
            assert!(soldier.is_token() && soldier.tapped);
            assert_eq!(soldier.controller, owner);
            assert_eq!(soldier.attacking, owner_is_active);
            assert_eq!(soldier.counters.get(CounterKind::PlusOne), 0);
        }
    }
}

#[test]
fn declaration_qualifies_flying_and_self_membership_only_when_attackers_commit() {
    const FLYING_OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 3),
        keywords: Keywords::FLYING,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureWithKeywordAttackDeclarationAtLeast {
                keyword: Keywords::FLYING,
                minimum: 2,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    const SELF_OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(2),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        }],
        ..CardRules::EMPTY
    };
    let skimmer_definition = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (skimmer_definition, &FLYING_OBSERVER),
        (Card::HillGiant, &SELF_OBSERVER),
    ]);
    let player = Player::P0;
    let mut root = scenario(player);
    let skimmer = spawn(&mut root, player, skimmer_definition, Zone::Battlefield);
    let battalion = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let flyer = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    root.state.objects[flyer as usize].gained_keywords = Keywords::FLYING;
    start_declaration(&mut root);

    let mut two = root.clone();
    for card in [battalion, flyer] {
        act(&mut two, Action::Attack { card });
    }
    act(&mut two, Action::FinishAttackers);
    assert_eq!(packets(&two).count(), 0);

    let mut flyers_without_battalion = root.clone();
    for card in [skimmer, flyer] {
        act(&mut flyers_without_battalion, Action::Attack { card });
    }
    act(&mut flyers_without_battalion, Action::FinishAttackers);
    assert_eq!(packets(&flyers_without_battalion).count(), 1);
    finish_declaration_triggers(&mut flyers_without_battalion, player.other());
    assert_eq!(
        flyers_without_battalion.counter_count(battalion, CounterKind::PlusOne),
        0
    );

    for card in [skimmer, battalion, flyer] {
        act(&mut root, Action::Attack { card });
    }
    act(&mut root, Action::FinishAttackers);
    assert_eq!(packets(&root).count(), 2);
    root.state.objects[flyer as usize].gained_keywords = Keywords::NONE;
    root.move_object(skimmer, Zone::Graveyard);
    root.remove_from_combat(flyer, root.object_ref(flyer));
    finish_declaration_triggers(&mut root, player.other());
    assert_eq!(root.counter_count(battalion, CounterKind::PlusOne), 1);
    assert_eq!(root.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn low_power_callback_samples_the_completed_damage_and_expires_at_cleanup() {
    const COMBAT_DRAW: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerPowerAtMost(2),
                ability: 0,
                once: false,
            }],
            ..INSTALL
        }],
        triggers: &[delayed(&[Instruction::Draw(PlayerSet::Controller, 1)])],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &COMBAT_DRAW)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let growing = put(&mut game, player, "Honor Troll", Zone::Battlefield);
    let unrelated = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut game,
        enemy,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    game.state.players[player.index()].life = 23;
    game.state.objects[growing as usize].gained_keywords = Keywords::LIFELINK;
    assert_eq!(game.stats(growing).power, 2);
    activate(&mut game, source, 0);
    game.move_object(source, Zone::Exile);

    let mut irrelevant = game.clone();
    irrelevant.apply_damage_batch(&[
        DamageEvent {
            source: irrelevant.damage_source(first),
            amount: 1,
            target: Target::Card(walker),
            combat: true,
            preventable: true,
        },
        DamageEvent {
            source: irrelevant.damage_source(first),
            amount: 1,
            target: Target::Player(enemy),
            combat: false,
            preventable: true,
        },
        DamageEvent {
            source: irrelevant.damage_source(unrelated),
            amount: 1,
            target: Target::Player(player),
            combat: true,
            preventable: true,
        },
    ]);
    assert!(!irrelevant.advance_replacements(false));
    assert_eq!(packets(&irrelevant).count(), 0);

    start_declaration(&mut game);
    for card in [first, second, growing] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    for _ in 0..20 {
        if game.state.players[enemy.index()].life == STARTING_LIFE - 6 {
            break;
        }
        if let Some(range) = game.damage_assignment_range() {
            act(
                &mut game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            choose(&mut game, |action| {
                matches!(action, Action::Pass | Action::FinishBlockers)
            });
        }
    }
    assert_eq!(game.state.players[enemy.index()].life, STARTING_LIFE - 6);
    assert_eq!(game.state.players[player.index()].life, 26);
    assert_eq!(game.stats(growing).power, 4);
    let mut recipients = packets(&game)
        .filter_map(|packet| packet.entering_object)
        .collect::<Vec<_>>();
    recipients.sort_unstable();
    assert_eq!(
        recipients,
        [game.object_ref(first), game.object_ref(second)]
    );
    game.change_controller(game.object_ref(first), enemy);
    game.move_object(second, Zone::Graveyard);
    finish_declaration_triggers(&mut game, enemy);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);

    let turn = game.state.turn;
    for _ in 0..24 {
        if game.state.turn != turn {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert!(game.state.turn > turn);
    assert!(
        game.state
            .combat_rules
            .as_ref()
            .is_none_or(|rules| { rules.turn_callbacks.is_empty() })
    );
}
