pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::LandsEnteredThisTurn,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(8)),
            Instruction::Skip(1),
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
