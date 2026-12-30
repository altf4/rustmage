pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::discard_from(
                PlayerSet::Each,
                AmountValue::Fixed(1),
            )],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::PLAYER),
            &[Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -6,
            one(TargetRule::PLAYER),
            &[Instruction::PartitionTargetPlayersPermanents],
        ),
    ],
    ..CardRules::EMPTY
};
