pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(1 | 32)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
