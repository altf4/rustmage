pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::FromTop(
            2,
        ))],
    ),
    ..CardRules::EMPTY
};
