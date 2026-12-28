pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::If {
                guard: StepGuard::Outlaw,
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -4, 0),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -1, 0),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
