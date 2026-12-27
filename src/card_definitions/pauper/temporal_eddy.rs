pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(3)), &[Instruction::OwnerLibraryNthFromTop(1)]),
    ..CardRules::EMPTY
};
