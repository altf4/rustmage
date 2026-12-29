pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::OwnerLibraryNthFromTop(1)],
    ),
    ..CardRules::EMPTY
};
