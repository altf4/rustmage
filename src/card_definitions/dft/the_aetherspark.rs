// Reverified complete typed behavior against pinned DFT Oracle and full XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachedCreaturePreventsSourceAttack],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::AttachedDealtCombatDamage,
        },
        &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Loyalty,
            amount: AmountValue::DamageEventAmount,
        }],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
            &[
                Instruction::AttachSource,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        ),
        ActivatedAbility::loyalty(-5, TargetPlan::NONE, &[Instruction::draw(2)]),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::any_color(10))],
        ),
    ],
    ..CardRules::EMPTY
};
