pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(0)),
        &[
            Instruction::Tap,
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Kinds(16),
                skip: 1,
            },
            Instruction::Destroy,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
