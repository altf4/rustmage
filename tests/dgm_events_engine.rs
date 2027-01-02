use crate::{forks::branch, passes, support::*};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

const DELAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
        &[
            Instruction::RememberCount(AmountValue::TargetSpellManaValue(0)),
            Instruction::Counter,
            Instruction::ScheduleStepWithCount {
                step: TriggerStep::Main1,
                relation: CastRelation::You,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::add_mana(
            ManaUnit::Combination,
            AmountValue::MovedCount,
        )],
    )],
    ..CardRules::EMPTY
};

#[test]
fn a_delayed_trigger_keeps_copied_x_and_only_needs_a_legal_target() {
    let _rules = fixture_rules::activate(&[(named("Cancel"), &DELAY)]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let original = put(&mut game, p, "Dread Summons", Zone::Hand);
    let counter = put(&mut game, q, "Cancel", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: original });
    act(&mut game, Action::ChooseX { value: 4 });
    pay(&mut game);
    let spell = game.state.stack.last().unwrap().clone();
    let copy = game.allocate_spell_copy(&spell, p);
    assert_eq!(copy.mana_value(), 6);
    let copy_id = copy.id;
    game.state.stack.push(copy);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Stack(copy_id)));
    let mut stale = game.clone();
    assert!(stale.counter_stack_item(copy_id, false));
    passes(&mut stale);
    assert!(stale.observe(q).delayed_steps.is_none());

    let mut uncounterable = game.clone();
    uncounterable.mark_spell_uncounterable(copy_id);
    passes(&mut uncounterable);
    assert_eq!(uncounterable.state.stack.last().unwrap().id, copy_id);
    assert_eq!(uncounterable.observe(p).delayed_steps.unwrap().len(), 1);
    passes(&mut game);
    assert_eq!(game.state.stack.last().unwrap().id, spell.id);
    assert!(game.counter_stack_item(spell.id, false));
    let before = game.object_ref(counter);
    game.move_object(counter, Zone::Hand);
    assert_ne!(game.object_ref(counter), before);
    for (active, step) in [(q, Step::Main2), (p, Step::Main1), (q, Step::Main1)] {
        game.state.active = active;
        game.begin_step(step);
        game.prepare_triggers();
        if active != q || step != Step::Main1 {
            assert!(game.state.stack.is_empty());
            continue;
        }
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].controller, q);
        assert!(matches!(
            game.state.stack[0].kind,
            StackKind::TriggeredAbility { .. }
        ));
        assert!(game.observe(q).delayed_steps.is_none());
    }
    let pool = game.state.players[q.index()].mana;
    passes(&mut game);
    assert_eq!(game.actor(), Some(q));
    let choice = game.observe(q).mana_combination.unwrap();
    assert!(!choice.guided);
    assert_eq!(choice.amount, 6);
    assert!(game.observe(p).mana_combination.is_none());
    for production in [[1, 1, 1, 1, 1, 1], [0, 0, 5, 0, 0, 0], [7, 0, 0, 0, 0, 0]] {
        reject(&mut game, Action::ChooseMana { production });
    }
    let production = [1, 1, 1, 1, 2, 0];
    let root = game.snapshot();
    act(&mut game, Action::ChooseMana { production });
    assert_eq!(
        game.state.players[q.index()].mana,
        std::array::from_fn(|i| pool[i] + production[i])
    );
    game.restore(&root).unwrap();
    branch(
        &mut game,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 6, 0],
        },
    );
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
}

#[test]
fn the_next_first_main_can_be_this_turn_and_zero_mana_needs_no_choice() {
    let _rules = fixture_rules::activate(&[(named("Cancel"), &DELAY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.begin_step(Step::Upkeep);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    let counter = put(&mut game, p, "Cancel", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(p.other())));
    cast(&mut game, counter, Some(Target::Spell(spell)));
    passes(&mut game);
    assert_eq!(game.observe(p).delayed_steps.unwrap().len(), 1);
    passes(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    passes(&mut game);
    assert_eq!(game.state.step, Step::Main1);
    assert_eq!(game.state.stack.len(), 1);
    passes(&mut game);
    branch(
        &mut game,
        Action::ChooseMana {
            production: [1, 0, 0, 0, 0, 0],
        },
    );
    assert_eq!(game.state.players[0].mana, [1, 0, 0, 0, 0, 0]);

    let mut game = scenario(p);
    let spell = put(&mut game, p, "Ornithopter", Zone::Hand);
    let counter = put(&mut game, p, "Cancel", Zone::Hand);
    cast(&mut game, spell, None);
    cast(&mut game, counter, Some(Target::Spell(spell)));
    passes(&mut game);
    let pool = game.state.players[0].mana;
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    passes(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[0].mana, pool);
}

#[test]
fn large_resolving_combination_checks_raw_membership_without_enumerating_splits() {
    const TOTAL: u64 = u32::MAX as u64 + 19;
    const MANY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Combination {
                mask: colors::ALL,
                amount: TOTAL,
            })],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &MANY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    game.state.players[0].mana = [5, 0, 0, 1, 0, 0];
    cast(&mut game, spell, None);
    passes(&mut game);
    Game::limit_next_legality_check(10_000);
    let menu = game.legal_action_space();
    assert!(menu.choices.len() <= 6);
    assert!(menu.manual_actions);
    let domain = menu.mana_combination.unwrap();
    assert_eq!(domain.amount, TOTAL);
    assert_eq!(domain.capacity[0], u32::MAX - 5);
    assert_eq!(domain.capacity[5], 0);
    let mixed = [u32::MAX - 5, 8, 8, 8, 0, 0];
    assert!(
        !menu
            .choices
            .contains(&Action::ChooseMana { production: mixed })
    );
    assert!(game.mana_combination_production_legal(mixed));
    for production in [
        [u32::MAX, 19, 0, 0, 0, 0],
        [u32::MAX - 5, 8, 8, 7, 0, 1],
        [42, 0, 0, 0, 0, 0],
    ] {
        assert!(!game.mana_combination_production_legal(production));
        reject(&mut game, Action::ChooseMana { production });
    }
    act(&mut game, Action::ChooseMana { production: mixed });
    assert_eq!(game.state.players[0].mana, [u32::MAX, 8, 8, 8, 0, 0]);
}

#[test]
fn an_uncounterable_copy_still_prohibits_its_own_controller_but_an_illegal_target_does_not() {
    const FORBID: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[
                Instruction::Counter,
                Instruction::ProhibitPlayersCastingThisTurn(PlayerSet::TargetController),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Cancel"), &FORBID)]);
    let p = Player::P0;
    for controller in [p, p.other()] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Divination", Zone::Hand);
        let counter = put(&mut game, p, "Cancel", Zone::Hand);
        cast(&mut game, spell, None);
        let original = game.state.stack.last().unwrap().clone();
        let copy = game.allocate_spell_copy(&original, controller);
        let id = copy.id;
        game.state.stack.push(copy);
        cast(&mut game, counter, Some(Target::Stack(id)));
        let mut stale = game.clone();
        assert!(stale.counter_stack_item(id, false));
        passes(&mut stale);
        assert!(!stale.casting_prohibited_for(controller));
        game.mark_spell_uncounterable(id);
        passes(&mut game);
        assert_eq!(game.state.stack.last().unwrap().id, id);
        assert!(game.casting_prohibited_for(controller));
        assert!(!game.casting_prohibited_for(controller.other()));
        settle(&mut game);
        assert_eq!(
            game.hand_count(controller),
            if controller == p { 4 } else { 2 }
        );
        game.finish_cleanup();
        assert!(!game.casting_prohibited_for(controller));
    }
}

#[test]
fn uncalled_flips_insert_a_run_of_turns_above_prior_turns_and_respect_skips() {
    const HEADS: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::FirstCoinFlipsHeads],
        }],
        ..CardRules::EMPTY
    };
    const FIVE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::FlipCoinsExtraTurns { coins: 5 }],
        ),
        ..CardRules::EMPTY
    };
    const ONE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::FlipCoinsExtraTurns { coins: 1 }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Swiftfoot Boots"), &HEADS),
        (named("Opt"), &FIVE),
        (Card::Shock, &ONE),
    ]);
    let p = Player::P0;
    let q = p.other();
    for (spell, seed, flips, forced, heads) in [
        ("Shock", 2, 1, false, 0),
        ("Opt", 42, 5, false, 2),
        ("Opt", 42, 5, true, 5),
    ] {
        let mut g = scenario(p);
        g.state.rng.0 = seed;
        g.add_extra_turn(q, false);
        if forced {
            put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
        }
        let card = put(&mut g, p, spell, Zone::Hand);
        cast(&mut g, card, None);
        act(&mut g, Action::Pass);
        let mut expected = g.state.rng;
        if !forced {
            let actual = (0..flips).map(|_| expected.below(2)).sum::<u64>();
            assert_eq!(actual, heads);
        }
        branch(&mut g, Action::Pass);
        assert_eq!(g.state.rng, expected);
        assert!(g.state.turn_skips.is_none());
        let public = g.observe(q);
        let facts = public.turn_facts.unwrap();
        assert!(facts[0].coin_flipped_this_turn);
        assert!(!facts[1].coin_flipped_this_turn);
        let turns = public.turn_schedule.unwrap().pending;
        assert_eq!(turns.len(), 1 + usize::from(heads > 0));
        assert_eq!((turns[0].player, turns[0].count), (q, 1));
        if heads > 0 {
            assert_eq!((turns[1].player, turns[1].count), (p, heads));
            g.state.turn_skips = Some(Box::new([1, 0]));
        }
        for remaining in (0..heads.max(1)).rev() {
            g.state.step = Step::End;
            g.give_priority();
            passes(&mut g);
            assert_eq!(g.state.active, if remaining > 0 { p } else { q });
        }
    }
}

const SPELL_WATCHER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledInstantSorceryDealsDamage,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn spell_damage_observes_each_copy_once_per_positive_batch_and_ignores_bites() {
    const SWEEP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                    exile_if_dies: None,
                },
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Glorious Anthem"), &SPELL_WATCHER),
        (Card::Shock, &SWEEP),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    put(&mut g, p, "Glorious Anthem", Zone::Battlefield);
    put(&mut g, q, "Glorious Anthem", Zone::Battlefield);
    let protected = put(&mut g, q, "Cerulean Drake", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(protected).damage, 0);
    assert_eq!(g.state.players[0].life, 20);
    let ours = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let theirs = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    let original = g.state.stack.last().unwrap().clone();
    let copy = g.allocate_spell_copy(&original, p);
    g.state.stack.push(copy);
    settle(&mut g);
    assert_eq!(
        (g.object_view(ours).damage, g.object_view(theirs).damage),
        (2, 2)
    );
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (22, 20));
    let bite = put(&mut g, p, "Bite Down", Zone::Hand);
    announce(&mut g, bite, &[Target::Card(ours), Target::Card(theirs)]);
    settle(&mut g);
    assert_eq!(g.object_view(theirs).zone, Zone::Graveyard);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (22, 20));
}

#[test]
fn separate_damage_events_from_one_spell_retrigger_and_permanent_spells_only_match_the_broader_observer()
 {
    const BROAD: CardRules = CardRules {
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::ControlledSpellDealsDamage,
            &[Instruction::gain_life(2)],
        )],
        ..SPELL_WATCHER
    };
    let _rules = fixture_rules::activate(&[
        (named("Glorious Anthem"), &SPELL_WATCHER),
        (named("Swiftfoot Boots"), &BROAD),
    ]);
    let p = Player::P0;
    let q = p.other();
    for (name, target, expected) in [
        ("Hill Giant", None, 2),
        ("Shock", Some(Target::Player(q)), 3),
    ] {
        let mut g = scenario(p);
        put(&mut g, p, "Glorious Anthem", Zone::Battlefield);
        put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
        let spell = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, spell, target);
        let event = DamageEvent {
            source: g.damage_source(spell),
            target: Target::Player(q),
            amount: 1,
            combat: false,
            preventable: true,
        };
        for batch in 1..=2 {
            g.apply_damage_batch(&[event]);
            while g.advance_replacements(false) {
                choose(&mut g, |a| {
                    matches!(
                        a,
                        Action::ChooseReplacement { .. }
                            | Action::ChooseResolvedDamageReplacement { .. }
                    )
                });
            }
            g.prepare_triggers();
            while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
            }
            while g.state.stack.len() > 1 {
                passes(&mut g);
            }
            assert_eq!(g.state.players[0].life, 20 + batch * expected);
            assert_eq!(g.state.players[1].life, 20 - batch);
        }
    }
}

const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const PRODUCER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Fixed(GREEN),
    )])],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTappedForMana,
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    ..CardRules::EMPTY
};
const LIFE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(2)]),
    ..CardRules::EMPTY
};
fn mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn a_mana_tap_during_casting_triggers_above_the_spell_even_with_automatic_payment() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRODUCER), (named("Giant Growth"), &LIFE)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [0; 6];
        let druid = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, p, "Giant Growth", Zone::Hand);
        let removal = put(&mut game, q, "Shock", Zone::Hand);
        branch(&mut game, Action::AnnounceCast { card: spell });
        let revision = game.revision();
        let attempt = game.observe(p).attempt.unwrap().attempt_id;
        let before = game.snapshot();
        let options = Default::default();
        let plan = game
            .plan_mana_payment(p, revision, attempt, &options)
            .unwrap();
        assert_eq!(game.snapshot(), before);
        assert_eq!(plan.status, rustmage::AutoTapStatus::Completed);
        assert_eq!(plan.actions.first(), Some(&mana(druid, 0, GREEN)));
        let mut manual = game.clone();
        for action in &plan.actions {
            branch(&mut manual, action.clone());
        }
        assert_eq!(
            game.auto_pay_mana(p, revision, attempt, &options).unwrap(),
            plan
        );
        assert_eq!(game.snapshot(), manual.snapshot());
        assert_eq!(game.state.stack.len(), 2);
        let trigger = &game.state.stack[1];
        assert!(matches!(trigger.kind, StackKind::TriggeredAbility { .. }));
        assert_eq!(trigger.controller, p);
        assert_eq!(trigger.source.unwrap().object, game.object_ref(druid));
        assert_eq!(trigger.event_player, Some(p));
        assert!(trigger.targets.is_empty());
        assert_eq!(game.state.players[q.index()].life, 20);
        act(&mut game, Action::Pass);
        cast(&mut game, removal, Some(Target::Card(druid)));
        passes(&mut game);
        assert_eq!(game.object_view(druid).zone, Zone::Graveyard);
        passes(&mut game);
        assert_eq!(game.state.players[q.index()].life, 19);
        assert_eq!(game.state.players[p.index()].life, 20);
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 22);
        assert_eq!(game.state.players[q.index()].life, 19);
    }
}

#[test]
fn undoing_the_mana_tap_drops_its_trigger_and_retaining_it_replays_exactly_once() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRODUCER), (named("Giant Growth"), &LIFE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let druid = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let card = put(&mut game, p, "Giant Growth", Zone::Hand);
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        p,
        card,
    )));
    act(&mut game, Action::AnnounceCast { card });
    branch(&mut game, mana(druid, 0, GREEN));
    assert_eq!(game.state.pending_triggers.len(), 1);
    assert!(game.state.stack.is_empty());
    game.finish_cast_rollback(false);
    for keep in [false, true] {
        let mut child = game.clone();
        branch(&mut child, Action::ChooseManaRollback { keep });
        assert_eq!(child.object_view(card).zone, Zone::Hand);
        assert_eq!(child.object_view(druid).tapped, keep);
        assert_eq!(
            child.state.players[p.index()].mana,
            if keep { GREEN } else { [0; 6] }
        );
        assert_eq!(child.state.stack.len(), usize::from(keep));
        settle(&mut child);
        assert_eq!(
            child.state.players[p.other().index()].life,
            if keep { 19 } else { 20 }
        );
    }
}

#[test]
fn a_granted_tap_triggers_for_the_exact_source_only_once_despite_bonus_mana() {
    const GRANT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[
            StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Ability,
                fragments: &[StaticAbilityFragment::tap_mana(
                    ManaRecipients::Controlled(CREATURE_KIND),
                    ManaProduction::Fixed(BLUE),
                )],
            },
            StaticAbilityGroup {
                line: 1,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::ControlledCreatureTapManaBonus(GREEN)],
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRODUCER), (Card::GrizzlyBears, &GRANT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[0].mana = [0; 6];
    let druid = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let grantor = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let source = game.object_ref(grantor);
    let mut ordinary = game.clone();
    ordinary.tap_objects_as(p, &[druid]);
    assert!(ordinary.state.pending_triggers.is_empty());
    for card in [grantor, druid] {
        branch(
            &mut game,
            Action::TapGrantedMana {
                card,
                grantor: source,
                production: BLUE,
            },
        );
        assert_eq!(game.state.stack.len(), usize::from(card == druid));
    }
    assert_eq!(game.state.players[0].mana, [0, 2, 0, 0, 2, 0]);
    assert_eq!(
        game.state.stack[0].source.unwrap().object,
        game.object_ref(druid)
    );
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 19);
}

#[test]
fn neither_zero_production_nor_a_mana_ability_without_a_tap_cost_counts() {
    const OTHER: CardRules = CardRules {
        activated: &[
            ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed([0; 6]))]),
            ActivatedAbility::untargeted(
                ActivationCost::ZERO.with_self_sacrifice(),
                &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
            ),
        ],
        ..PRODUCER
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OTHER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let source = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    for (ability, output) in [(0, [0; 6]), (1, GREEN)] {
        let mut child = game.clone();
        branch(&mut child, mana(source, ability, output));
        assert_eq!(child.state.players[p.index()].mana, output);
        assert!(child.state.stack.is_empty());
        assert!(child.state.pending_triggers.is_empty());
    }
}

#[test]
fn tapping_for_an_activation_queues_the_trigger_above_the_paid_ability() {
    const ABILITY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[])),
            &[Instruction::gain_life(3)],
        )],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &PRODUCER), (Card::GrizzlyBears, &ABILITY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[0].mana = [0; 6];
    let druid = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    branch(&mut game, crate::activation(recipient, 0));
    branch(&mut game, mana(druid, 0, GREEN));
    assert_eq!(game.state.pending_triggers.len(), 1);
    assert!(game.state.stack.is_empty());
    branch(&mut game, Action::PayCosts { payment: GREEN });
    assert_eq!(game.state.stack.len(), 2);
    assert!(matches!(
        game.state.stack[0].kind,
        StackKind::ActivatedAbility { .. }
    ));
    assert_eq!(
        game.state.stack[1].source.unwrap().object,
        game.object_ref(druid)
    );
    passes(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (20, 19)
    );
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (23, 19)
    );
}
