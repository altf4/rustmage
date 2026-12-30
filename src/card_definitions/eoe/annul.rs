pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(ARTIFACT_KIND | ENCHANTMENT_KIND)),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
