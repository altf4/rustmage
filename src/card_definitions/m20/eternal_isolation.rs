pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtLeast(4),
        }),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    ),
    ..CardRules::EMPTY
};
