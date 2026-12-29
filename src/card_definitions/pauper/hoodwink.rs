pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(LAND_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
