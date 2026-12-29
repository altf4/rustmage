pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::OwnerLibraryNthFromTop(2)],
    ),
    ..CardRules::EMPTY
};
