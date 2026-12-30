pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(ARTIFACT_KIND | ENCHANTMENT_KIND | PLANESWALKER_KIND)),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
