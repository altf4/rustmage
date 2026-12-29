pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::LandsEnteredThisTurn, 1),
                skip: 2,
            },
            Instruction::draw(3),
            Instruction::Skip(1),
            Instruction::draw(2),
        ],
    ),
    ..CardRules::EMPTY
};
