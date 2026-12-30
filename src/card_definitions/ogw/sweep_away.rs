pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Attacking,
                skip: 3,
            },
            Instruction::may(2),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};
