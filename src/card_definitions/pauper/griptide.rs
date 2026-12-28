pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::OwnerLibraryNthFromTop(1)],
    ),
    ..CardRules::EMPTY
};
