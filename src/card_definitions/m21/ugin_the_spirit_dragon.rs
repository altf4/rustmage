const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(2),
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            program: &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::ExileColoredPermanentsAtMost(AmountValue::ChosenX),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-10),
            program: &[
                Instruction::gain_life(7),
                Instruction::draw(7),
                Instruction::DeployFilteredHandPermanents {
                    maximum: 7,
                    filter: SearchFilter::Any,
                },
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
