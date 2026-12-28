pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ReturnToHand,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                }),
                minimum: 1,
                skip: 3,
            },
            Instruction::May { skip: 2 },
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
