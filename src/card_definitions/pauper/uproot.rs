pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    ),
    ..CardRules::EMPTY
};
