pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                2,
                2,
            )],
        ),
        ActivatedAbility::loyalty(
            -9,
            one(TargetRule::CREATURE),
            &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::ControllerLife),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
