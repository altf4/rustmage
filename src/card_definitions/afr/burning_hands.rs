pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Colors(16),
                skip: 2,
            },
            Instruction::damage(6),
            Instruction::Skip(1),
            Instruction::damage(2),
        ],
    ),

    ..CardRules::EMPTY
};
