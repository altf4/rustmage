pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY, Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};
