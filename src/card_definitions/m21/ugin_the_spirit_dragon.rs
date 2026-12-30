pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(2, one(TargetRule::Any), &[Instruction::damage(3)]),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::ExileColoredPermanentsAtMost(AmountValue::ChosenX),
            ],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[
                Instruction::gain_life(7),
                Instruction::draw(7),
                Instruction::DeployFilteredHandPermanents {
                    maximum: 7,
                    filter: SearchFilter::Any,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
