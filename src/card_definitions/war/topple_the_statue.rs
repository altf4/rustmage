pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(0)),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Kinds(16),
                skip: 1,
            },
            Instruction::DESTROY,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
