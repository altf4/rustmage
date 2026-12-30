pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PERMANENT),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Kinds(ARTIFACT_KIND),
                skip: 1,
            },
            Instruction::DESTROY,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
