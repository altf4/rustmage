pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, -4, 0),
            Instruction::If {
                guard: StepGuard::ControlsPermanentSubtypeAny(&["Wizard"]),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
