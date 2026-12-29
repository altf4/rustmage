pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    ),
    ..CardRules::EMPTY
};
