use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    delayed_attacker(audit);
    const REPLACE: CardRules = CardRules {
        extras: &CardExtras {
            opening_hand_battlefield: true,
            zone_replacement: Some(ZoneReplacementRule::ExileSelfForExtraTurn),
            ..CardExtras::EMPTY
        },
        ..opener(2, 2)
    };
    const OTHER: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            opening_hand_battlefield: true,
            zone_replacement: Some(ZoneReplacementRule::ExileAllCardsAndTokens),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    for extra in [false, true] {
        let mut t = Deal::new(&["Grizzly Bears", "Rest in Peace", "Shock"])
            .rules("Grizzly Bears", &REPLACE)
            .rules("Rest in Peace", &OTHER)
            .start(audit);
        let card = t.id("Grizzly Bears");
        t.cast("Shock", Some(Target::Card(card)));
        t.pass();
        assert_eq!(t.kind(), K::ZoneReplacement);
        let effect = if extra {
            ZoneReplacementKind::ExileForExtraTurn
        } else {
            ZoneReplacementKind::Exile
        };
        t.act(Action::ChooseZoneReplacement { effect });
        assert_eq!(t.game().object_view(card).zone, Zone::Exile);
        t.main_phase(2);
        assert_eq!(t.game().state.active, if extra { P0 } else { P1 });
    }

    // The same player can apply either a one-shot or an ongoing skip.
    // Force the flip through a played static ability to avoid seed assumptions.
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::FirstCoinFlipsHeads,
                StaticAbilityFragment::SkipExtraTurns,
            ],
        }],
        ..opener(1, 1)
    };
    const SKIP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            &[
                Instruction::FlipCoinsSkipTurns { coins: 1 },
                Instruction::ExtraTurn {
                    power_up_prohibited: false,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    for accept in [false, true] {
        let mut t = Deal::new(&["Savannah Lions", "Opt"])
            .rules("Savannah Lions", &PROVIDER)
            .rules("Opt", &SKIP)
            .start(audit);
        t.cast("Opt", Some(Target::Player(P0)));
        t.pass();
        t.until(K::SpendTurnSkip);
        t.act(Action::ChooseOptional { accept });
        t.main_phase(2);
        assert_eq!(t.game().state.active, P1);
        assert_eq!(
            t.game().observe(P0).players[0].turns_to_skip,
            u64::from(!accept)
        );
    }
}

fn delayed_attacker(audit: &mut Audit) {
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            opening_hand_battlefield: true,
            starting_loyalty: 5,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const ATTACKER: CardRules = CardRules {
        triggers: &[
            TriggeredAbility::untargeted(
                TriggerCondition::SelfAttacks,
                &[Instruction::ExileSourceUntilNextTurnAttackers { ability: 1 }],
            ),
            TriggeredAbility::untargeted(
                TriggerCondition::Reflexive,
                &[Instruction::ReturnDelayedExilesAttacking],
            ),
        ],
        ..opener(2, 4)
    };
    let mut t = Deal::new(&["Grizzly Bears"])
        .other(&["The Eternal Wanderer"])
        .rules("Grizzly Bears", &ATTACKER)
        .rules("The Eternal Wanderer", &WALKER)
        .start(audit);
    let card = t.id("Grizzly Bears");
    t.until(K::Attackers);
    t.act(Action::Attack { card });
    t.act(Action::FinishAttackers);
    t.main_phase(3);
    assert_eq!(t.game().object_view(card).zone, Zone::Exile);
    t.until(K::Attackers);
    t.act(Action::FinishAttackers);
    t.until(K::EntryAttackingDefender);
    let defender = CombatDefender::Planeswalker(t.game().object_ref(t.id("The Eternal Wanderer")));
    t.act(Action::ChooseEntryAttackingDefender { defender });
    t.until(K::Blockers);
    assert_eq!(t.game().state.attackers[0].defender, Some(defender));
    assert!(!t.game().state.players[P0.index()].attacked_this_turn);
}

#[test]
fn counter_receipt_and_remaining_extra_turns_survive_skip_reconstruction() {
    const SAGE: CardRules = CardRules {
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            TargetPlan::NONE,
            &[
                Instruction::AllSourceCounterCost {
                    kind: CounterKind::PlusOne,
                },
                Instruction::ExtraTurns(AmountValue::Divided {
                    value: &AmountValue::PaidSourceCounterQuantity(CounterKind::PlusOne),
                    divisor: std::num::NonZeroU16::new(5).unwrap(),
                }),
            ],
        )],
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::FirstCoinFlipsHeads,
                StaticAbilityFragment::SkipExtraTurns,
            ],
        }],
        ..opener(1, 1)
    };
    const ADD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                12,
            )],
        ),
        ..CardRules::EMPTY
    };
    const SKIP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            &[Instruction::FlipCoinsSkipTurns { coins: 1 }],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Hill Giant", "Opt", "Divination"])
        .rules("Hill Giant", &SAGE)
        .rules("Opt", &ADD)
        .rules("Divination", &SKIP)
        .start(&mut audit);
    t.cast("Opt", Some(t.target("Hill Giant")));
    t.pass();
    t.cast("Divination", Some(Target::Player(P0)));
    t.pass();
    t.activate("Hill Giant", 0);
    assert_eq!(
        t.game().state.stack[0]
            .source_counter_payment
            .unwrap()
            .amount,
        12
    );
    t.pass();
    t.until(K::SpendTurnSkip);
    assert_eq!(
        t.game().observe(P1).turn_schedule.unwrap().pending[0].count,
        2
    );
    t.act(Action::ChooseOptional { accept: false });
    assert_eq!(t.kind(), K::SpendTurnSkip);
    assert_eq!(
        t.game().observe(P1).turn_schedule.unwrap().pending[0].count,
        1
    );
    t.act(Action::ChooseOptional { accept: true });
    t.main_phase(2);
    assert_eq!(t.game().state.active, P1);
    assert!(t.game().state.turn_schedule.is_none());
    audit.check(&[K::SpendTurnSkip]);
}
