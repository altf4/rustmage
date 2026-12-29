pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::damage(3), Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};
