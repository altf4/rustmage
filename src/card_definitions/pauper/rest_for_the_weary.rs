pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::LandsEnteredThisTurn, 1),
                skip: 2,
            },
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(8)),
            Instruction::Skip(1),
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
