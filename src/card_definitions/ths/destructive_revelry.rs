pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY, Instruction::DamageTargetController(2)],
    ),
    ..CardRules::EMPTY
};
