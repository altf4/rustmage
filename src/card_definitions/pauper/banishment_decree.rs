pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16 | 32)),
        &[Instruction::OwnerLibraryNthFromTop(1)],
    ),
    ..CardRules::EMPTY
};
