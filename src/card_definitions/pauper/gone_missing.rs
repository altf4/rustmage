pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PERMANENT),
        &[
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
            Instruction::investigate(Card::from_catalogue_id(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
