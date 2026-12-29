// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CreatureEntriesThisTurn { other: false }, 1),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
