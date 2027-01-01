//! Rebuild actor-specific combat, damage, and mana decisions through ordinary play.
use super::*;
use rustmage_core::cards::authored::one;

#[test]
fn simultaneous_combat_shield_split_is_the_defending_players_choice() {
    const BODY: CardRules = opener(2, 4);
    const SHIELD: CardRules = spell(&[Instruction::PreventNextCombatDamageToController(
        AmountValue::Fixed(2),
    )]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Bear Cub", "Grizzly Bears"])
        .other(&[STARTER, "Opt"])
        .rules("Bear Cub", &BODY)
        .rules("Grizzly Bears", &BODY)
        .rules("Opt", &SHIELD)
        .start(&mut audit);
    t.act(Action::Pass);
    t.pick(|action| matches!(action, Action::ActivateMana { .. }));
    t.resolve("Opt");
    for viewer in [P0, P1] {
        let view = t.game().observe(viewer);
        assert!(matches!(view.creature_damage_shields[0].scope,
            CreatureDamageShieldScope::NextDamage { combat_only: true, remaining: 2, recipient }
            if recipient.target == Target::Player(P1)));
    }
    t.until(K::Attackers);
    for name in ["Bear Cub", "Grizzly Bears"] {
        t.act(Action::Attack { card: t.id(name) });
    }
    t.act(Action::FinishAttackers);
    t.until(K::Replacement);
    assert_eq!(t.game().actor(), Some(P1));
    let events = t
        .game()
        .observe(P1)
        .replacement_choice
        .unwrap()
        .damage_event_order;
    assert_eq!(events.len(), 2);
    t.act(Action::ChooseDamageEvent {
        index: events[0].index,
    });
    t.pick(|a| {
        matches!(
            a,
            Action::ChooseDamagePrevention {
                prevention: DamagePreventionKind::RecipientThisTurn { amount: 1, .. },
                ..
            }
        )
    });
    assert_eq!(t.game().state.players[1].life, 18);
    assert!(t.game().observe(P1).creature_damage_shields.is_empty());
    audit.check(&[K::Attackers, K::Replacement]);
}

#[test]
fn delayed_combat_effect_replays_the_original_block_and_locks_the_attacker() {
    const ATTACKER: CardRules = CardRules {
        keywords: Keywords::VIGILANCE.union(Keywords::HASTE),
        ..opener(1, 5)
    };
    const BLOCKER: CardRules = opener(1, 5);
    const TARGET: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::CREATURE),
            &[
                Instruction::Untap(Subject::Targets),
                Instruction::ScheduleEndCombatThisTurnWithTargets { ability: 0 },
            ],
        ),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::TapCreaturesBlockedByDelayedObjectsThisTurn],
        )],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Bear Cub", "Opt"])
        .other(&["Grizzly Bears"])
        .rules("Bear Cub", &ATTACKER)
        .rules("Grizzly Bears", &BLOCKER)
        .rules("Opt", &TARGET)
        .start(&mut audit);
    let attacker = t.id("Bear Cub");
    let blocker = t.id("Grizzly Bears");
    t.cast("Opt", Some(Target::Card(blocker)));
    t.pass();
    t.until(K::Attackers);
    t.act(Action::Attack { card: attacker });
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    t.act(Action::Block { blocker, attacker });
    t.act(Action::FinishBlockers);
    let pair = (t.game().object_ref(blocker), t.game().object_ref(attacker));
    for viewer in [P0, P1] {
        assert_eq!(
            t.game().observe(viewer).declared_block_pairs_this_turn,
            [pair]
        );
    }
    assert!(!t.game().object_view(attacker).tapped);
    for _ in 0..36 {
        if t.game().state.step == Step::Main2 {
            break;
        }
        match t.kind() {
            K::Priority => t.act(Action::Pass),
            K::OrderTriggers | K::Damage => t.first(t.kind()),
            other => panic!("Unexpected combat decision {other:?}"),
        }
    }
    assert_eq!(t.game().state.step, Step::Main2);
    assert!(t.game().object_view(attacker).tapped);
    for viewer in [P0, P1] {
        let view = t.game().observe(viewer);
        assert_eq!(view.declared_block_pairs_this_turn, [pair]);
        assert_eq!(view.next_controller_untap_locks, [pair.1]);
    }
    t.main_phase(2);
    assert!(
        t.game()
            .observe(P1)
            .declared_block_pairs_this_turn
            .is_empty()
    );
    t.main_phase(3);
    assert!(t.game().object_view(attacker).tapped);
    assert!(t.game().observe(P0).next_controller_untap_locks.is_empty());
    audit.check(&[K::Attackers, K::Blockers]);
}

#[test]
fn land_receives_five_intrinsic_mana_abilities_only_after_the_aura_enters() {
    const AURA: CardRules = CardRules {
        effect: Effect::Aura(one(TargetRule::LAND)),
        aura: Some(AuraSpec::LAND),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedLandAllBasicTypes],
        }],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Plains", "Pacifism"])
        .rules("Pacifism", &AURA)
        .start(&mut audit);
    let land = t.id("Plains");
    t.land("Plains");
    let tap = Action::TapGrantedMana {
        card: land,
        grantor: t.game().object_ref(land),
        production: [0, 0, 0, 1, 0, 0],
    };
    t.reject(tap.clone());
    t.cast("Pacifism", Some(Target::Card(land)));
    t.pass();
    let view = t.game().object_view(land);
    assert!(
        BasicLandType::ALL
            .into_iter()
            .all(|kind| view.has_subtype(kind.name()))
    );
    let before = t.game().state.players[0].mana[3];
    t.act(tap);
    assert_eq!(t.game().state.players[0].mana[3], before + 1);
    assert!(t.game().object_view(land).tapped);
    audit.check(&[K::Priority]);
}

#[test]
fn a_regeneration_ban_is_public_while_the_following_scry_is_private() {
    const BODY: CardRules = opener(2, 5);
    const BURN: CardRules = on_creature(&[
        Instruction::damage(4),
        Instruction::ProhibitRegenerationThisTurn(Subject::Targets),
        Instruction::scry(1),
    ]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Shock"])
        .other(&["Grizzly Bears"])
        .rules("Grizzly Bears", &BODY)
        .rules("Shock", &BURN)
        .top(&["Mountain"])
        .start(&mut audit);
    let creature = t.id("Grizzly Bears");
    t.cast("Shock", Some(Target::Card(creature)));
    t.pass();
    for seat in [P0, P1] {
        let view = t.game().observe(seat);
        assert_eq!(
            view.regeneration_prohibited_this_turn,
            [t.game().object_ref(creature)]
        );
        assert_eq!(view.library_choice.is_some(), seat == P0);
    }
    let card = t.game().observe(P0).library_choice.unwrap().remaining[0].id;
    t.act(Action::ArrangeLibrary {
        card,
        destination: LibraryDestination::Top,
    });
    assert_eq!(t.game().object_view(creature).damage, 4);
    t.main_phase(2);
    assert!(
        t.game()
            .observe(P0)
            .regeneration_prohibited_this_turn
            .is_empty()
    );
    audit.check(&[K::EffectLibrary]);
}

#[test]
fn division_on_the_trigger_keeps_paid_x_and_the_return_damage_sources() {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
            &[
                Instruction::ActivationXWithMinimum {
                    symbols: 2,
                    minimum: 0,
                },
                Instruction::Monstrosity(AmountValue::ChosenX),
            ],
        )],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfBecomesMonstrous,
            targets: TargetPlan::up_to(usize::MAX, TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::DamageDivided {
                    total: AmountValue::ChosenX,
                    remember_creatures: false,
                },
                Instruction::PowerDamage {
                    sources: &[0],
                    recipients: CreaturePowerDamageRecipients::AbilitySource,
                    factor: 1,
                },
            ],
        }],
        ..opener(4, 5)
    };
    const VICTIM: CardRules = opener(2, 4);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Hill Giant"])
        .other(&["Bear Cub", "Grizzly Bears"])
        .rules("Hill Giant", &SOURCE)
        .rules("Bear Cub", &VICTIM)
        .rules("Grizzly Bears", &VICTIM)
        .start(&mut audit);
    t.announce_ability("Hill Giant", 0);
    t.act(Action::ChooseX { value: 3 });
    t.finish_payment();
    t.pass();
    if t.kind() == K::OrderTriggers {
        t.first(K::OrderTriggers);
    }
    t.target_card("Bear Cub");
    t.target_card("Grizzly Bears");
    if t.kind() == K::Targets {
        t.act(Action::FinishTargets);
    }
    t.reject(Action::AllocateTargetAmount { amount: 0 });
    t.act(Action::AllocateTargetAmount { amount: 1 });
    t.act(Action::AllocateTargetAmount { amount: 2 });
    t.pass();
    for (name, amount) in [("Bear Cub", 1), ("Grizzly Bears", 2), ("Hill Giant", 4)] {
        assert_eq!(t.game().object_view(t.id(name)).damage, amount);
    }
    audit.check(&[K::X, K::Targets, K::TargetAmount]);
}
