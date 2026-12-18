pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::Damage(3), Instruction::Scry(1)],
    ),
    ..CardRules::EMPTY
};
