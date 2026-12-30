pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(0)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    ),
    ..CardRules::EMPTY
};
