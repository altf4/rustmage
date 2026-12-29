pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ENCHANTMENT),
        &[Instruction::DESTROY, Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};
