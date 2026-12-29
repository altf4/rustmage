pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Colors(colors::GREEN),
                skip: 2,
            },
            Instruction::damage(6),
            Instruction::Skip(1),
            Instruction::damage(2),
        ],
    ),

    ..CardRules::EMPTY
};
