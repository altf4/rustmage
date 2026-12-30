const DESCEND_FOUR: StepGuard = StepGuard::at_least(
    StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
    4,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -5, -5),
            Instruction::If {
                guard: DESCEND_FOUR,
                skip: 1,
            },
            Instruction::grow(Subject::Targets, -5, -5),
        ],
    ),
    ..CardRules::EMPTY
};
