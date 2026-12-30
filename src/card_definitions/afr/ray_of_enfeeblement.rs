pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Colors(colors::WHITE),
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -4, -4),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -4, -1),
        ],
    ),

    ..CardRules::EMPTY
};
