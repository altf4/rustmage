pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::discard_from(
                    PlayerSet::Each,
                    AmountValue::Fixed(1),
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                one(TargetRule::PLAYER),
                &[Instruction::sacrifice(
                    PlayerSet::Targeted,
                    SacrificeFilter::CREATURE,
                    1,
                )],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-6),
                one(TargetRule::PLAYER),
                &[Instruction::PartitionTargetPlayersPermanents],
            )
        },
    ],
    ..CardRules::EMPTY
};
