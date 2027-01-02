pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            one(TargetRule::OPPONENT),
            &[Instruction::ExileTargetLibraryLinked(3)],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::ReturnLinkedCreatureAtLoyaltyX(&["Nightmare"]),
            ],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[Instruction::ExileOpposingHandAndGraveyardLinked],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
