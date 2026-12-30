pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[
                Instruction::gain_life(2),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE),
            &[
                Instruction::EXILE,
                Instruction::GainLife(PlayerSet::TargetController, AmountValue::Fixed(2)),
            ],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
