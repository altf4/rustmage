pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::MayPutHandLand {
                tapped: true,
                skip: 0,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                    minimum: 8,
                    skip: 2,
                },
                Instruction::draw(2),
                Instruction::Skip(1),
                Instruction::draw(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
