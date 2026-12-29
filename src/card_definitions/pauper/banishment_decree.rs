pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND)),
        &[Instruction::OwnerLibraryNthFromTop(1)],
    ),
    ..CardRules::EMPTY
};
